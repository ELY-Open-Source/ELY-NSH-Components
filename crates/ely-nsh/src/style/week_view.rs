//! WeekView: days side by side over an hour scale, each event a block in its day at its time, overlapping ones side by side; DayView is its one-day look.

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, Timelike};
use nsh_base::theme;
use nsh_core::{element::is_desktop, geometry::relative, prelude::*};

use super::{
    scroll_area::{ScrollAreaVariant, scroll_area},
    tokens::{
        FONT_MONO, FONT_SANS, LINE, RADIUS, SPACE_SMALL, TEXT_CAPTION, WEIGHT_TITLE, focus_inset,
    },
    typography::{body, label},
};
use crate::{
    alias, copy,
    headless::{
        clock::local_now,
        motion::QUICK_MS,
        schedule::{Placed, Scale, ScheduleEvent, clock, lanes_of, place, read},
    },
};

/// The height of an hour.
const HOUR: f32 = 48.0;
/// The width of the hour scale.
const GUTTER: f32 = 48.0;

/// The look of a [`WeekView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WeekViewVariant {
    /// Seven days from `start`.
    #[default]
    Default,
    /// The day `start` alone (DayView).
    Day,
}

/// The props of [`WeekView`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WeekViewProps {
    /// What screen readers call the schedule.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The events; each in its day at its time.
    #[prop(default)]
    pub events: Prop<Vec<ScheduleEvent>>,
    /// The first day shown, ISO; empty for today.
    #[prop(default)]
    pub start: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<WeekViewVariant>,
    /// The first hour on the scale, 0 to 23.
    #[prop(default = 8)]
    pub first_hour: Prop<u32>,
    /// The hour the scale ends at, after `first_hour`, up to 24.
    #[prop(default = 20)]
    pub last_hour: Prop<u32>,
}

/// The events of a [`WeekView`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WeekViewEvent {
    /// An event was pressed: its id.
    Press(SharedString),
}

/// The scale from hour `first` to hour `last`, blocks at least `least` tall; an error names hours that do not form a span of one day.
pub(crate) fn scale_of(first: u32, last: u32, least: f32) -> Result<Scale, String> {
    if first < last && last <= 24 {
        Ok(Scale {
            from: first * 3600,
            to: last * 3600,
            hour: HOUR,
            least,
        })
    } else {
        Err(copy::WEEK_VIEW_BAD_HOURS
            .replace("{first}", &first.to_string())
            .replace("{last}", &last.to_string()))
    }
}

/// The least height of an event block with its 2pt gap: half an hour on desktops, a 44pt target elsewhere.
pub(crate) fn least(desktop: bool) -> f32 {
    if desktop { HOUR / 2.0 } else { 46.0 }
}

/// The least width of a lane with its 2pt gap: 32pt on desktops, a 44pt target elsewhere.
fn lane_width(desktop: bool) -> f32 {
    if desktop { 32.0 } else { 46.0 }
}

/// What screen readers hear for an event.
fn spoken(p: &Placed) -> SharedString {
    copy::WEEK_VIEW_EVENT
        .replace("{title}", &p.timed.event.title)
        .replace("{day}", &p.timed.start.format("%Y-%m-%d").to_string())
        .replace("{start}", &clock(p.timed.start))
        .replace("{end}", &clock(p.timed.end))
        .into()
}

/// The first day shown: `start`, else the day of `now`; an error names a start that is not an ISO date.
fn first_day(start: &str, now: NaiveDateTime) -> Result<NaiveDate, String> {
    if start.is_empty() {
        return Ok(now.date());
    }
    NaiveDate::parse_from_str(start, "%Y-%m-%d").map_err(|e| {
        log::error!(target: "ely_nsh::week_view", "start {start:?} is not an ISO date ({e})");
        copy::WEEK_VIEW_BAD_START.replace("{start}", start)
    })
}

/// The key of a drawn block: it is rebuilt only when what it shows changes.
fn key(p: &Placed) -> String {
    format!(
        "{}|{}|{}|{}|{}|{}|{}|{}",
        p.timed.event.id,
        p.timed.event.title,
        p.timed.start,
        p.timed.end,
        p.lane,
        p.lanes,
        p.top,
        p.height
    )
}

/// Days in columns over an hour scale; each event is a press target in Tab order by time, the current time a line in the accent.
#[component]
pub fn WeekView(props: WeekViewProps, cx: Scope<WeekViewEvent>) -> impl IntoElement {
    let days = move || {
        if props.variant.get() == WeekViewVariant::Day {
            1
        } else {
            7
        }
    };
    let desktop = is_desktop();
    let now = signal(local_now());
    set_interval(std::time::Duration::from_secs(60), move || {
        now.set(local_now())
    });
    let setup = computed(move || {
        let scale = scale_of(
            props.first_hour.get(),
            props.last_hour.get(),
            least(desktop),
        )?;
        let first = first_day(&props.start.get(), now.get())?;
        Ok::<_, String>((scale, first))
    });
    let scale = move || setup.with(|s| s.as_ref().map(|(s, _)| *s).ok());
    let first = move || {
        setup
            .with(|s| s.as_ref().map(|(_, f)| *f).ok())
            .unwrap_or_default()
    };
    let read_events = computed(move || read(&props.events.get()));
    let laid = computed(move || match scale() {
        Some(scale) => read_events.with(|(good, _)| place(good, first(), days(), scale)),
        None => (Vec::new(), Vec::new()),
    });
    effect(move || {
        let bad = read_events.with(|(_, bad)| bad.clone());
        if !bad.is_empty() {
            log::error!(target: "ely_nsh::week_view", "events with no forward span inside one day: {bad:?}");
        }
        let outside = laid.with(|(_, outside)| outside.clone());
        if !outside.is_empty() {
            log::info!(target: "ely_nsh::week_view", "events off the hour scale, not drawn: {outside:?}");
        }
    });
    let height = move || scale().map_or(0.0, |s| s.height());
    let base = if desktop { 0.0 } else { 96.0 };
    // One width per day for heads and columns: room for every lane of its busiest group.
    let widths = computed(move || {
        laid.with(|(placed, _)| {
            (0..days())
                .map(|d| {
                    let lanes = lanes_of(placed, d) as f32 * lane_width(desktop);
                    if days() == 1 { lanes } else { lanes.max(base) }
                })
                .collect::<Vec<f32>>()
        })
    });
    let width_of = move |day: usize| widths.with(|w| w.get(day).copied().unwrap_or(0.0));

    let head = move |day: usize| {
        let date = move || first() + Duration::days(day as i64);
        view()
            .flex_1()
            .min_w(move || px(width_of(day)))
            .flex_col()
            .gap(px(4.0))
            .pb(px(8.0))
            .child(label(move || {
                SharedString::from(copy::WEEKDAYS[date().weekday().num_days_from_sunday() as usize])
            }))
            .child(
                text(move || date().day().to_string())
                    .font_family(FONT_MONO.family)
                    .font_weight(WEIGHT_TITLE)
                    .text_size(px(16.0))
                    .text_color(move || theme().foreground),
            )
    };
    let block = move |p: Placed| {
        let id = p.timed.event.id.clone();
        let lane = 1.0 / p.lanes as f32;
        nsh_base::button()
            .absolute()
            .top(px(p.top))
            .left(relative(p.lane as f32 * lane))
            .w(relative(lane))
            .h(px(p.height - 2.0))
            .pr(px(2.0))
            .px(px(8.0))
            .py(px(4.0))
            .flex_col()
            .gap(px(2.0))
            .overflow_hidden()
            .rounded(RADIUS)
            .border_l(px(2.0))
            .border_color(move || theme().primary)
            .bg(move || theme().muted)
            .transition_colors()
            .duration(QUICK_MS)
            .hover(|s| s.border_color(theme().foreground))
            .focus(|s| focus_inset(s, theme().ring))
            .accessibility_label(Some(spoken(&p)))
            .on_press(move || cx.emit(WeekViewEvent::Press(id.clone())))
            .child(
                text(p.timed.event.title.clone())
                    .font_family(FONT_SANS.family)
                    .font_weight(WEIGHT_TITLE)
                    .text_size(TEXT_CAPTION)
                    .text_color(move || theme().foreground)
                    .truncate(),
            )
            .child(
                text(format!("{}–{}", clock(p.timed.start), clock(p.timed.end)))
                    .font_family(FONT_MONO.family)
                    .truncate()
                    .text_size(px(10.0))
                    .text_color(move || theme().muted_foreground),
            )
            .into_element()
    };
    let now_line = move |day: usize| {
        when(
            move || {
                let n = now.get();
                scale().is_some_and(|s| {
                    n.date() == first() + Duration::days(day as i64)
                        && (s.from..s.to).contains(&n.num_seconds_from_midnight())
                })
            },
            move || {
                let top = move || {
                    let n = now.get().num_seconds_from_midnight();
                    scale().map_or(0.0, |s| (n - s.from) as f32 / 3600.0 * HOUR)
                };
                view()
                    .absolute()
                    .top(move || px(top()))
                    .left(px(0.0))
                    .w(relative(1.0))
                    .h(LINE)
                    .bg(move || theme().primary)
                    .label(SharedString::from(copy::WEEK_VIEW_NOW))
            },
        )
    };
    let column = move |day: usize| {
        let lines = move || {
            (0..scale().map_or(0, |s| (s.to - s.from) / 3600))
                .map(|_| {
                    view()
                        .h(px(HOUR))
                        .border_t(LINE)
                        .border_color(move || theme().border)
                        .into_element()
                })
                .collect::<Vec<_>>()
        };
        view()
            .relative()
            .flex_1()
            .min_w(move || px(width_of(day)))
            .h(move || px(height()))
            .border_l(LINE)
            .border_color(move || theme().border)
            .child(dynamic(lines))
            .child(each(
                move || {
                    // Mounted, and so tabbed, by start time, whatever lane a block takes.
                    let mut day_blocks = laid.with(|(placed, _)| {
                        placed
                            .iter()
                            .filter(|p| p.day == day)
                            .cloned()
                            .collect::<Vec<_>>()
                    });
                    day_blocks.sort_by_key(|p| (p.timed.start, p.timed.end));
                    day_blocks
                },
                key,
                move |p, _| block(p.get_untracked()),
            ))
            .child(now_line(day))
    };
    let week = move || {
        let gutter = view().w(px(GUTTER)).flex_col().child(dynamic(move || {
            let (first, last) = scale().map_or((0, 0), |s| (s.from / 3600, s.to / 3600));
            (first..last)
                .map(|h| {
                    text(format!("{h:02}"))
                        .h(px(HOUR))
                        .font_family(FONT_MONO.family)
                        .text_size(px(10.0))
                        .text_color(move || theme().muted_foreground)
                        .into_element()
                })
                .collect::<Vec<_>>()
        }));
        let heads = view().flex_row().pl(px(GUTTER)).child(dynamic(move || {
            (0..days())
                .map(|d| head(d).into_element())
                .collect::<Vec<_>>()
        }));
        let grid = view().flex_row().child(gutter).child(dynamic(move || {
            (0..days())
                .map(|d| column(d).into_element())
                .collect::<Vec<_>>()
        }));
        view().flex_col().flex_1().child(heads).child(grid)
    };
    let invalid = move || read_events.with(|(_, bad)| bad.len());
    let broken = move || setup.with(|s| s.as_ref().err().cloned());
    view()
        .flex_col()
        .flex_1()
        .min_h(px(0.0))
        .gap(SPACE_SMALL)
        .child(when(
            move || invalid() > 0,
            move || {
                body(move || {
                    SharedString::from(
                        copy::SCHEDULE_INVALID.replace("{n}", &invalid().to_string()),
                    )
                })
                .role(AccessibilityRole::Text)
                .text_color(move || theme().foreground)
            },
        ))
        .child(when(
            move || broken().is_some(),
            move || {
                body(move || SharedString::from(broken().unwrap_or_default()))
                    .role(AccessibilityRole::Text)
                    .text_color(move || theme().foreground)
            },
        ))
        .child(when(
            move || broken().is_none(),
            move || {
                scroll_area().label(props.label).child(
                    scroll_area()
                        .variant(ScrollAreaVariant::Horizontal)
                        .child(week()),
                )
            },
        ))
}

alias!(
    WeekView,
    WeekViewVariant::Day,
    #[doc = "One day over an hour scale, each event a block at its time."]
    DayView
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bad_hours_and_starts_are_errors_not_stand_ins() {
        assert!(scale_of(8, 20, least(true)).is_ok());
        for (f, l) in [(20, 8), (8, 8), (0, 25)] {
            let e = scale_of(f, l, least(true)).unwrap_err();
            assert!(!e.contains('{'), "{e}");
        }
        let now = local_now();
        assert_eq!(first_day("", now), Ok(now.date()));
        assert!(first_day("next week", now).is_err());
    }
}
