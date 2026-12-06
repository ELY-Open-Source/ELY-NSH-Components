//! Calendar: NSH's month grid drawn in the library's type; one date or a range, monospace days, 44pt days on touch screens.

use chrono::NaiveDate;
use nsh_base::{CalendarEntry, CalendarItemKind, CalendarValue, Date, Matcher, theme};
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    glyph::{Glyph, paint},
    resolve,
    tokens::{FONT_SANS, SPACE_SMALL, TEXT_BODY, TEXT_CAPTION, WEIGHT_TITLE},
    typography::label,
};
use crate::copy;

/// The look of a [`Calendar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CalendarVariant {
    /// One date.
    #[default]
    Default,
    /// A range: the first press starts it, the second ends it; the days between sit on a muted band.
    Range,
}

/// The props of [`Calendar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CalendarProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The date or range (`"2026-12-05"`, `[start, end]`); the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<CalendarValue>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CalendarVariant>,
    /// Months side by side on desktops; touch screens show one.
    #[prop(default = 1)]
    pub months: Prop<u32>,
    /// The day the weeks start on, `0` Sunday to `6` Saturday.
    #[prop(default = 1)]
    pub first_day_of_week: Prop<u32>,
    /// The first date that can be picked, ISO; empty for none.
    #[prop(default)]
    pub min: Prop<SharedString>,
    /// The last date that can be picked, ISO; empty for none.
    #[prop(default)]
    pub max: Prop<SharedString>,
}

/// The events of a [`Calendar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CalendarEvent {
    /// A day was picked, or a range's end.
    Change(Date),
}

/// An ISO date, or none for an empty string; a malformed one logs and counts as none.
pub(crate) fn iso(text: &str) -> Option<NaiveDate> {
    if text.is_empty() {
        return None;
    }
    match NaiveDate::parse_from_str(text, "%Y-%m-%d") {
        Ok(date) => Some(date),
        Err(e) => {
            log::error!(target: "ely_nsh::calendar", "{text:?} is not an ISO date: {e}");
            None
        }
    }
}

/// The days outside `[min, max]`, or none when neither is set.
pub(crate) fn bounds(min: &str, max: &str) -> Option<Matcher> {
    let (before, after) = (iso(min), iso(max));
    (before.is_some() || after.is_some()).then_some(Matcher::Interval { before, after })
}

/// The classes of every item: 44pt on touch screens with no gap between, so seven fit 308pt, the ring inset, the pick in the accent, a range's middle on muted.
pub(crate) fn item_class(desktop: bool) -> &'static str {
    if desktop {
        "h-9 min-w-9 flex-1 items-center justify-center rounded-sm border border-transparent font-mono text-sm font-light text-foreground transition-colors duration-120 hover:bg-muted data-outside:text-muted-foreground data-today:border-border data-range-middle:bg-muted data-range-middle:text-foreground selected:bg-primary selected:text-primary-foreground disabled:opacity-40 focus:border-ring"
    } else {
        "h-11 min-w-11 flex-1 items-center justify-center rounded-sm border border-transparent font-mono text-base font-light text-foreground transition-colors duration-120 data-outside:text-muted-foreground data-today:border-border data-range-middle:bg-muted data-range-middle:text-foreground selected:bg-primary selected:text-primary-foreground disabled:opacity-40 focus:border-ring"
    }
}

/// One item's content from what it is: arrows, names in the sans face, numbers in the item's monospace.
pub(crate) fn item(entry: &CalendarEntry) -> AnyElement {
    let words = |s: &'static str| {
        text(s)
            .font_family(FONT_SANS.family)
            .text_size(TEXT_CAPTION)
            .into_element()
    };
    match entry.kind {
        CalendarItemKind::Previous | CalendarItemKind::Next => {
            let glyph = if entry.kind == CalendarItemKind::Previous {
                Glyph::ChevronLeft
            } else {
                Glyph::ChevronRight
            };
            canvas(move || paint(glyph, TEXT_BODY.0, resolve(theme().foreground)))
                .size(TEXT_BODY)
                .into_element()
        }
        CalendarItemKind::MonthToggle => text(copy::MONTHS[month_index(entry.month)])
            .font_family(FONT_SANS.family)
            .font_weight(WEIGHT_TITLE)
            .text_size(TEXT_BODY)
            .into_element(),
        CalendarItemKind::Weekday => {
            label(copy::WEEKDAYS[entry.value.clamp(0, 6) as usize]).into_element()
        }
        CalendarItemKind::Month => words(copy::MONTHS_SHORT[month_index(entry.value as u32)]),
        CalendarItemKind::Day => text(entry.value.to_string()).into_element(),
        CalendarItemKind::YearToggle | CalendarItemKind::Year => {
            text(entry.year.to_string()).into_element()
        }
    }
}

/// A month number 1–12 as an index; out of range logs and reads January.
fn month_index(month: u32) -> usize {
    if (1..=12).contains(&month) {
        month as usize - 1
    } else {
        log::error!(target: "ely_nsh::calendar", "month {month} is out of 1 to 12");
        0
    }
}

/// NSH's calendar, styled: the grid, its header and the item drawings; shared with DatePicker.
pub(crate) fn grid(
    value: impl Fn() -> CalendarValue + 'static,
    range: impl Fn() -> bool + 'static,
    months: impl Fn() -> u32 + 'static,
    first_day_of_week: impl Fn() -> u32 + 'static,
    min: Prop<SharedString>,
    max: Prop<SharedString>,
) -> nsh_base::CalendarElement {
    nsh_base::calendar()
        .value(value)
        .range(range)
        .number_of_months(move || if is_desktop() { months().max(1) } else { 1 })
        .first_day_of_week(move || first_day_of_week().min(6))
        .disabled_matcher(move || bounds(&min.get(), &max.get()))
        .previous_accessibility_label(Some(SharedString::from(copy::CALENDAR_PREVIOUS)))
        .next_accessibility_label(Some(SharedString::from(copy::CALENDAR_NEXT)))
        .header_class(Some(SharedString::from("flex-row items-center gap-1 pb-3")))
        .body_class(Some(SharedString::from("flex-row gap-6")))
        .month_class(Some(SharedString::from("flex-col gap-1")))
        .row_class(move || {
            Some(SharedString::from(if is_desktop() {
                "flex-row gap-1"
            } else {
                "flex-row"
            }))
        })
        .item_class(move || Some(SharedString::from(item_class(is_desktop()))))
        .render_item(item)
}

/// A month of days under its name and arrows; arrows, Page Up/Down and Home/End move through it, Return picks.
#[component]
pub fn Calendar(props: CalendarProps, cx: Scope<CalendarEvent>) -> impl IntoElement {
    let range = move || props.variant.get() == CalendarVariant::Range;
    let grid = grid(
        move || props.value.get(),
        range,
        move || props.months.get(),
        move || props.first_day_of_week.get(),
        props.min,
        props.max,
    )
    .on_change(move |date: &Date| cx.emit(CalendarEvent::Change(*date)));
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(move || props.label.get())
        .child(when(
            move || !props.label.get().is_empty(),
            move || label(props.label),
        ))
        .child(grid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_read_iso_dates_and_leave_out_empty_ends() {
        assert!(bounds("", "").is_none());
        match bounds("2026-01-01", "") {
            Some(Matcher::Interval { before, after }) => {
                assert_eq!(before, NaiveDate::from_ymd_opt(2026, 1, 1));
                assert_eq!(after, None);
            }
            _ => panic!("an interval"),
        }
        assert!(bounds("01/01/2026", "").is_none());
    }

    #[test]
    fn touch_items_are_44pt() {
        assert!(item_class(false).contains("h-11"));
        assert!(item_class(true).contains("h-9"));
    }
}
