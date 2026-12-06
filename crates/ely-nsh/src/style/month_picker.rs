//! MonthPicker: twelve months of a year in a three-column grid under the year and its arrows; YearPicker is its look for a page of twelve years.

use nsh_base::theme;
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    adapt::touch_target,
    form_field::named,
    glyph::Glyph,
    icon_button::icon_button,
    tokens::{FONT_MONO, FONT_SANS, LINE, RADIUS, SPACE_SMALL, Size, WEIGHT_TITLE, focus_ring},
    typography::label,
};
use crate::{
    alias, copy,
    headless::{clock::local_now, motion::QUICK_MS},
};

/// The look of a [`MonthPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MonthPickerVariant {
    /// The months of one year; the arrows turn the year.
    #[default]
    Default,
    /// Twelve years; the arrows turn the page (YearPicker).
    Year,
}

/// The props of [`MonthPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MonthPickerProps {
    /// The name above it, uppercased; also what screen readers call the set.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The month (`"2026-12"`) or year (`"2026"`), empty for none; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<MonthPickerVariant>,
    /// Small, default or large cells.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No focus and no picking; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`MonthPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MonthPickerEvent {
    /// A month (`"2026-12"`) or year (`"2026"`) was picked.
    Change(SharedString),
}

/// The year a value names, if it names one.
pub(crate) fn year_of(value: &str) -> Option<i32> {
    value.get(..4).and_then(|y| y.parse().ok())
}

/// The first year of the page of twelve that holds `year`.
pub(crate) fn page_of(year: i32) -> i32 {
    year - year.rem_euclid(12)
}

/// The twelve cells shown from `shown` (a year, or a page's first year): each value with its text.
pub(crate) fn cells(variant: MonthPickerVariant, shown: i32) -> Vec<(SharedString, SharedString)> {
    match variant {
        MonthPickerVariant::Default => (0..12)
            .map(|m| {
                (
                    format!("{shown:04}-{:02}", m + 1).into(),
                    copy::MONTHS_SHORT[m].into(),
                )
            })
            .collect(),
        MonthPickerVariant::Year => (shown..shown + 12)
            .map(|y| (y.to_string().into(), y.to_string().into()))
            .collect(),
    }
}

/// This year in the local time zone.
fn this_year() -> i32 {
    use chrono::Datelike;
    local_now().year()
}

/// A cell's side and text size per step; 44pt tall on touch screens.
fn metrics(size: Size, desktop: bool) -> (f32, f32) {
    let (h, t) = match size {
        Size::Small => (32.0, 12.0),
        Size::Default => (40.0, 14.0),
        Size::Large => (48.0, 16.0),
    };
    (if desktop { h } else { h.max(44.0) }, t)
}

/// One keyboard stop for the set: arrows move and pick, as NSH's radio group does; the arrows above turn the year or page.
#[component]
pub fn MonthPicker(props: MonthPickerProps, cx: Scope<MonthPickerEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let variant = move || props.variant.get();
    let start = year_of(&props.value.get_untracked()).unwrap_or_else(this_year);
    let shown = signal(match props.variant.get_untracked() {
        MonthPickerVariant::Default => start,
        MonthPickerVariant::Year => page_of(start),
    });
    let step = move || {
        if variant() == MonthPickerVariant::Year {
            12
        } else {
            1
        }
    };
    let title = move || match variant() {
        MonthPickerVariant::Default => shown.get().to_string(),
        MonthPickerVariant::Year => format!("{} – {}", shown.get(), shown.get() + 11),
    };
    let year = move || variant() == MonthPickerVariant::Year;
    let previous = move || {
        if year() {
            copy::YEAR_PICKER_PREVIOUS
        } else {
            copy::MONTH_PICKER_PREVIOUS
        }
    };
    let next = move || {
        if year() {
            copy::YEAR_PICKER_NEXT
        } else {
            copy::MONTH_PICKER_NEXT
        }
    };
    let metric = move || metrics(props.size.get(), is_desktop());
    let header = view()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(
            icon_button()
                .glyph(Glyph::ChevronLeft)
                .label(move || SharedString::from(previous()))
                .size(Size::Small)
                .disabled(props.disabled)
                .on_press(move || shown.update(|y| *y -= step())),
        )
        .child(
            text(title)
                .flex_1()
                .text_center()
                .font_family(FONT_MONO.family)
                .font_weight(WEIGHT_TITLE)
                .text_size(px(14.0))
                .text_color(move || theme().foreground),
        )
        .child(
            icon_button()
                .glyph(Glyph::ChevronRight)
                .label(move || SharedString::from(next()))
                .size(Size::Small)
                .disabled(props.disabled)
                .on_press(move || shown.update(|y| *y += step())),
        );
    let cell = move |cell: ReadSignal<(SharedString, SharedString)>, _: ReadSignal<usize>| {
        let checked = move || props.value.get() == cell.get().0;
        let face = nsh_base::radio()
            .checked(checked)
            .disabled(props.disabled)
            .accessibility_label(move || Some(cell.get().1))
            .on_change(move |_: &bool| cx.emit(MonthPickerEvent::Change(cell.get_untracked().0)))
            .flex_1()
            .h(move || px(metric().0))
            .items_center()
            .justify_center()
            .rounded(RADIUS)
            .border(LINE)
            .border_color(move || {
                if checked() {
                    theme().primary
                } else {
                    theme().border
                }
            })
            .bg(move || {
                if checked() {
                    theme().primary
                } else {
                    theme().background
                }
            })
            .transition_colors()
            .duration(QUICK_MS)
            .hover(move |s| {
                s.border_color(move || {
                    if checked() {
                        theme().primary_foreground
                    } else {
                        theme().muted_foreground
                    }
                })
            })
            .focus(focus_ring)
            .child(
                text(move || cell.get().1)
                    .font_family(move || {
                        if variant() == MonthPickerVariant::Year {
                            FONT_MONO.family
                        } else {
                            FONT_SANS.family
                        }
                    })
                    .text_size(move || px(metric().1))
                    .text_color(move || {
                        if checked() {
                            theme().primary_foreground
                        } else {
                            theme().foreground
                        }
                    }),
            );
        touch_target(face)
    };
    let rows = move |row: usize| {
        view().flex_row().gap(px(8.0)).child(each(
            move || {
                cells(variant(), shown.get())
                    .into_iter()
                    .skip(row * 3)
                    .take(3)
                    .collect::<Vec<_>>()
            },
            |c| c.0.clone(),
            cell,
        ))
    };
    let set = nsh_base::radio_group()
        .flex_col()
        .gap(px(8.0))
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .child(rows(0))
        .child(rows(1))
        .child(rows(2))
        .child(rows(3));
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .min_w(px(240.0))
        .role(AccessibilityRole::Group)
        .label(spoken)
        .child(when(
            move || !props.label.get().is_empty(),
            move || label(props.label),
        ))
        .child(header)
        .child(set)
}

alias!(
    MonthPicker,
    MonthPickerVariant::Year,
    #[doc = "A year from a page of twelve; the arrows turn the page."]
    YearPicker
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn months_carry_their_year_and_years_come_in_pages_of_twelve() {
        let months = cells(MonthPickerVariant::Default, 2026);
        assert_eq!(months.len(), 12);
        assert_eq!(months[11].0, "2026-12");
        assert_eq!(page_of(2026), 2016);
        assert_eq!(page_of(-1), -12);
        let years = cells(MonthPickerVariant::Year, 2016);
        assert_eq!(
            (years[0].0.as_ref(), years[11].0.as_ref()),
            ("2016", "2027")
        );
        assert_eq!(year_of("2026-12"), Some(2026));
        assert_eq!(year_of(""), None);
    }

    #[test]
    fn touch_cells_reach_44pt() {
        for size in [Size::Small, Size::Default, Size::Large] {
            assert!(metrics(size, false).0 >= 44.0);
        }
    }
}
