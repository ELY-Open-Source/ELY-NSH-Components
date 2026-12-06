//! DatePicker: a trigger showing the date in monospace that opens the Calendar beside it; its looks pick a range, or a date and its time.

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use nsh_base::{CalendarValue, Date, DateTime, HourCycle, PopoverEvent, TimeOfDay, TimePrecision};
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    calendar,
    form_field::named,
    select::trigger,
    time_picker,
    tokens::{SPACE_SMALL, Size},
    typography::label,
};
use crate::{alias, copy};

/// The look of a [`DatePicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DatePickerVariant {
    /// One date; a pick closes it.
    #[default]
    Default,
    /// A range over two months on desktops; the second pick closes it (DateRangePicker).
    Range,
    /// A date and its time of day under the calendar; it stays open while both change (DateTimePicker).
    DateTime,
}

/// The props of [`DatePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DatePickerProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The date (`"2026-12-05"`), date and time (`"2026-12-05T09:30"`) or range (`[start, end]`); the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<DateTime>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DatePickerVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// It does not open; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The first date that can be picked, ISO; empty for none.
    #[prop(default)]
    pub min: Prop<SharedString>,
    /// The last date that can be picked, ISO; empty for none.
    #[prop(default)]
    pub max: Prop<SharedString>,
    /// 24 hours, or 12 with AM and PM (DateTime look).
    #[prop(default)]
    pub hour_cycle: Prop<HourCycle>,
}

/// The events of a [`DatePicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DatePickerEvent {
    /// A date, a range's end or a time was picked.
    Change(DateTime),
}

/// What the trigger shows: ISO dates, a range joined by an en dash, the time after its date.
pub(crate) fn shown(value: DateTime, with_time: bool) -> String {
    let day = |d: NaiveDateTime| d.format("%Y-%m-%d").to_string();
    match value {
        DateTime::Single(None) | DateTime::Range(None, None) => String::new(),
        DateTime::Single(Some(d)) if with_time => d.format("%Y-%m-%d %H:%M").to_string(),
        DateTime::Single(Some(d)) => day(d),
        DateTime::Range(a, b) => format!(
            "{} – {}",
            a.map(day).unwrap_or_default(),
            b.map(day).unwrap_or_default()
        ),
    }
}

/// The calendar's dates of a value.
pub(crate) fn dates(value: DateTime) -> Date {
    match value {
        DateTime::Single(d) => Date::Single(d.map(|d| d.date())),
        DateTime::Range(a, b) => Date::Range(a.map(|d| d.date()), b.map(|d| d.date())),
    }
}

/// A picked day as the value: its time kept from `before`, else the time set before any date (`pending`), else midnight.
pub(crate) fn picked(day: NaiveDate, before: DateTime, pending: Option<NaiveTime>) -> DateTime {
    let time = match before {
        DateTime::Single(Some(d)) => d.time(),
        _ => pending.unwrap_or(NaiveTime::MIN),
    };
    DateTime::Single(Some(day.and_time(time)))
}

/// A calendar's range as the value, at midnight.
fn range(start: Option<NaiveDate>, end: Option<NaiveDate>) -> DateTime {
    let at = |d: NaiveDate| d.and_time(NaiveTime::MIN);
    DateTime::Range(start.map(at), end.map(at))
}

/// A trigger with the date; pressing it opens the Calendar, Escape or a press outside closes it.
#[component]
pub fn DatePicker(props: DatePickerProps, cx: Scope<DatePickerEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let variant = move || props.variant.get();
    let open = signal(false);
    // A time set while there is no date yet; it joins the first date picked.
    let pending = signal(None::<NaiveTime>);
    let text = move || {
        let now = shown(props.value.get(), variant() == DatePickerVariant::DateTime);
        if !now.is_empty() {
            return SharedString::from(now);
        }
        SharedString::from(match variant() {
            DatePickerVariant::Default => copy::DATE_PICKER_PLACEHOLDER,
            DatePickerVariant::Range => copy::DATE_RANGE_PLACEHOLDER,
            DatePickerVariant::DateTime => copy::DATE_TIME_PLACEHOLDER,
        })
    };
    let empty = move || shown(props.value.get(), false).is_empty();
    let face = trigger(
        text,
        empty,
        || false,
        move || !empty(),
        props.size,
        props.disabled,
    )
    .accessibility_label(move || {
        let now = shown(props.value.get(), variant() == DatePickerVariant::DateTime);
        Some(match now.is_empty() {
            true => spoken(),
            false => format!("{}, {now}", spoken()).into(),
        })
    });
    let grid = calendar::grid(
        move || CalendarValue::Controlled(dates(props.value.get())),
        move || variant() == DatePickerVariant::Range,
        move || {
            if variant() == DatePickerVariant::Range {
                2
            } else {
                1
            }
        },
        || 1,
        props.min,
        props.max,
    )
    .on_change(move |date: &Date| match *date {
        Date::Single(Some(day)) => {
            cx.emit(DatePickerEvent::Change(picked(
                day,
                props.value.get_untracked(),
                pending.get_untracked(),
            )));
            pending.set(None);
            if variant() != DatePickerVariant::DateTime {
                open.set(false);
            }
        }
        Date::Range(start, end) => {
            cx.emit(DatePickerEvent::Change(range(start, end)));
            open.set(false);
        }
        Date::Single(None) => {}
    });
    let time = when(
        move || variant() == DatePickerVariant::DateTime,
        move || {
            time_picker::field(
                move || match props.value.get() {
                    DateTime::Single(Some(d)) => Some(TimeOfDay(d.time())),
                    _ => pending.get().map(TimeOfDay),
                },
                || TimePrecision::Minute,
                props.hour_cycle,
                props.size,
                props.disabled,
                move || SharedString::from(copy::DATE_TIME_TIME),
            )
            .on_change(move |t: &TimeOfDay| match props.value.get_untracked() {
                DateTime::Single(Some(d)) => {
                    cx.emit(DatePickerEvent::Change(DateTime::Single(Some(
                        d.date().and_time(t.0),
                    ))));
                }
                _ => {
                    log::info!(target: "ely_nsh::date_picker", "time {} waits for a date", t.0);
                    pending.set(Some(t.0));
                }
            })
        },
    );
    let popover = nsh_base::popover()
        .open(move || Some(open.get()))
        .on_open_change(move |event: &PopoverEvent| {
            if let PopoverEvent::OpenChange(now, _) = event {
                open.set(*now);
            }
        })
        .placement(Placement::Bottom)
        .align(Align::Start)
        .offset(px(4.0))
        .popup_class(move || {
            Some(SharedString::from(if is_desktop() {
                "p-4 gap-3 border border-border bg-popover rounded-lg transition-opacity duration-160"
            } else {
                "p-1 gap-3 border border-border bg-popover rounded-lg transition-opacity duration-160"
            }))
        })
        .popup_starting_class(Some(SharedString::from("opacity-0")))
        .popup_ending_class(Some(SharedString::from("opacity-0")))
        .trigger(face)
        .child(view().flex_col().gap(SPACE_SMALL).child(grid).child(time));
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .child(when(
            move || !props.label.get().is_empty(),
            move || label(props.label),
        ))
        .child(popover)
}

alias!(
    DatePicker,
    DatePickerVariant::Range,
    #[doc = "A range of dates over two months on desktops; the second pick closes it."]
    DateRangePicker
);
alias!(
    DatePicker,
    DatePickerVariant::DateTime,
    #[doc = "A date and its time of day, set together in one popup."]
    DateTimePicker
);

#[cfg(test)]
mod tests {
    use super::*;

    fn at(y: i32, m: u32, d: u32, h: u32, min: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(y, m, d)
            .unwrap()
            .and_hms_opt(h, min, 0)
            .unwrap()
    }

    #[test]
    fn the_trigger_reads_iso_dates_ranges_and_times() {
        assert_eq!(shown(DateTime::Single(None), false), "");
        assert_eq!(
            shown(DateTime::Single(Some(at(2026, 12, 5, 9, 30))), false),
            "2026-12-05"
        );
        assert_eq!(
            shown(DateTime::Single(Some(at(2026, 12, 5, 9, 30))), true),
            "2026-12-05 09:30"
        );
        assert_eq!(
            shown(
                DateTime::Range(Some(at(2026, 12, 1, 0, 0)), Some(at(2026, 12, 7, 0, 0))),
                false
            ),
            "2026-12-01 – 2026-12-07"
        );
    }

    #[test]
    fn a_new_day_keeps_the_time_already_set() {
        let before = DateTime::Single(Some(at(2026, 12, 5, 9, 30)));
        let day = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        assert_eq!(
            picked(day, before, None),
            DateTime::Single(Some(at(2026, 12, 9, 9, 30)))
        );
        assert_eq!(
            picked(day, DateTime::Single(None), None),
            DateTime::Single(Some(at(2026, 12, 9, 0, 0)))
        );
        let one = NaiveTime::from_hms_opt(1, 0, 0);
        assert_eq!(
            picked(day, DateTime::Single(None), one),
            DateTime::Single(Some(at(2026, 12, 9, 1, 0)))
        );
    }
}
