//! AgendaView: events listed by day under a small day heading, each a row with its monospace times and title, in NSH's virtual list.

use chrono::{Datelike, NaiveDate};
use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    adapt::touch_height,
    tokens::{FONT_MONO, SPACE_SMALL, focus_ring},
    typography::{body, label},
};
use crate::{
    copy,
    headless::{
        clock::local_now,
        motion::QUICK_MS,
        schedule::{ScheduleEvent, Timed, by_day, read},
    },
};

/// The props of [`AgendaView`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgendaViewProps {
    /// What screen readers call the list.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The events, listed by start.
    #[prop(default)]
    pub events: Prop<Vec<ScheduleEvent>>,
}

/// The events of an [`AgendaView`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgendaViewEvent {
    /// A row was pressed: its event's id.
    Press(SharedString),
}

/// One row of the list: a day's heading or one of its events.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Entry {
    /// A day, over its events.
    Day(NaiveDate),
    /// An event.
    Event(Timed),
}

/// The days in order, each followed by its events.
pub(crate) fn entries(good: &[Timed]) -> Vec<Entry> {
    by_day(good)
        .into_iter()
        .flat_map(|(date, list)| {
            std::iter::once(Entry::Day(date)).chain(list.into_iter().map(Entry::Event))
        })
        .collect()
}

/// What screen readers hear for a row.
fn spoken(t: &Timed) -> SharedString {
    copy::AGENDA_EVENT
        .replace("{start}", &t.start.format("%H:%M").to_string())
        .replace("{title}", &t.event.title)
        .into()
}

/// Days in order, each a heading over its rows, in recycled rows of NSH's virtual list; a row is a press target in Tab order, 44pt on touch screens.
#[component]
pub fn AgendaView(props: AgendaViewProps, cx: Scope<AgendaViewEvent>) -> impl IntoElement {
    let read_events = computed(move || read(&props.events.get()));
    effect(move || {
        let bad = read_events.with(|(_, bad)| bad.clone());
        if !bad.is_empty() {
            log::error!(target: "ely_nsh::agenda_view", "events without a forward span inside one day: {bad:?}");
        }
    });
    let list = computed(move || read_events.with(|(good, _)| entries(good)));
    let event = move |t: Timed| {
        let id = t.event.id.clone();
        nsh_base::button()
            .flex_row()
            .items_center()
            .gap(SPACE_SMALL)
            .min_h(move || px(touch_height(36.0)))
            .px(px(8.0))
            .rounded(px(2.0))
            .transition_colors()
            .duration(QUICK_MS)
            .hover(|s| s.bg(move || theme().muted))
            .focus(focus_ring)
            .accessibility_label(Some(spoken(&t)))
            .on_press(move || cx.emit(AgendaViewEvent::Press(id.clone())))
            .child(
                text(format!(
                    "{}–{}",
                    t.start.format("%H:%M"),
                    t.end.format("%H:%M")
                ))
                .w(px(96.0))
                .font_family(FONT_MONO.family)
                .text_size(px(12.0))
                .text_color(move || theme().muted_foreground),
            )
            .child(
                body(t.event.title.clone())
                    .flex_1()
                    .text_color(move || theme().foreground),
            )
            .into_element()
    };
    let day = move |date: NaiveDate| {
        let heading = if date == local_now().date() {
            copy::AGENDA_TODAY
        } else {
            copy::WEEKDAYS[date.weekday().num_days_from_sunday() as usize]
        };
        view()
            .flex_row()
            .items_baseline()
            .gap(px(8.0))
            .px(px(8.0))
            .pt(px(16.0))
            .pb(px(4.0))
            .child(label(SharedString::from(heading)))
            .child(
                text(date.format("%Y-%m-%d").to_string())
                    .font_family(FONT_MONO.family)
                    .text_size(px(10.0))
                    .text_color(move || theme().muted_foreground),
            )
            .into_element()
    };
    let row = move |at: Position| {
        dynamic(move || match list.with(|l| l.get(at.index()).cloned()) {
            Some(Entry::Day(date)) => day(date),
            Some(Entry::Event(t)) => event(t),
            None => view().into_element(),
        })
    };
    let note = move || {
        let bad = read_events.with(|(_, bad)| bad.len());
        if bad > 0 {
            Some(SharedString::from(
                copy::SCHEDULE_INVALID.replace("{n}", &bad.to_string()),
            ))
        } else if read_events.with(|(good, _)| good.is_empty()) {
            Some(SharedString::from(copy::AGENDA_EMPTY))
        } else {
            None
        }
    };
    view()
        .flex_col()
        .flex_1()
        .min_h(px(0.0))
        .gap(SPACE_SMALL)
        .child(when(
            move || note().is_some(),
            move || {
                body(move || note().unwrap_or_default())
                    .role(AccessibilityRole::Text)
                    .text_color(move || theme().foreground)
            },
        ))
        .child(
            virtual_list(move || list.with(|l| l.len()), row)
                .flex_1()
                .min_h(px(0.0))
                .estimated_item_size(px(40.0))
                .role(AccessibilityRole::Region)
                .label(props.label),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::headless::schedule::ScheduleEvent;

    #[test]
    fn days_lead_their_events_in_order() {
        let (good, _) = read(&[
            ScheduleEvent {
                id: "b".into(),
                title: "B".into(),
                start: "2026-12-08T09:00".into(),
                end: "2026-12-08T10:00".into(),
            },
            ScheduleEvent {
                id: "a".into(),
                title: "A".into(),
                start: "2026-12-07T09:00".into(),
                end: "2026-12-07T10:00".into(),
            },
        ]);
        let list = entries(&good);
        assert_eq!(list.len(), 4);
        assert!(matches!(&list[0], Entry::Day(d) if d.day() == 7));
        assert!(matches!(&list[1], Entry::Event(t) if t.event.id == "a"));
        assert!(matches!(&list[2], Entry::Day(d) if d.day() == 8));
    }
}
