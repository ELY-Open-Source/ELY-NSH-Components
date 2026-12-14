//! 1824 ItineraryTimeline: the trip day by day: each day's plans under its date plate, today tagged, and a key to add a plan. (compose f117ead0)

use ely_nsh_base::{AgendaViewVariant, ButtonVariant, StackVariant, agenda_view, button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ItineraryTimeline`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ItineraryTimelineProps {
    /// Each plan: date, from, to, title and detail.
    #[prop(default)]
    pub events: Prop<Vec<Vec<SharedString>>>,
    /// Ruled or compact.
    #[prop(default)]
    pub variant: Prop<ItineraryTimelineVariant>,
}

/// The looks of [`ItineraryTimeline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ItineraryTimelineVariant {
    /// Ruled.
    #[default]
    Ruled,
    /// Compact.
    Compact,
}

/// What a [`ItineraryTimeline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ItineraryTimelineEvent {
    /// A plan was picked.
    #[args(plan)]
    Select(u32),
    /// Add plan was pressed.
    Add,
}

/// the trip day by day: each day's plans under its date plate, today tagged, and a key to add a plan.
#[component]
pub fn ItineraryTimeline(props: ItineraryTimelineProps, cx: Scope<ItineraryTimelineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    agenda_view().label(copy::IT_LABEL()).events(props.events).weekdays(split(copy::IT_WEEKDAYS())).months(split(copy::IT_MONTHS())).today(copy::IT_TODAY()).empty(copy::IT_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { ItineraryTimelineVariant::Ruled => AgendaViewVariant::Ruled, ItineraryTimelineVariant::Compact => AgendaViewVariant::Compact }))
                        .on_select(move |i: &u32| cx.emit(ItineraryTimelineEvent::Select(*i)))
                )
                .child(
                    button().label(copy::IT_ADD()).variant(ButtonVariant::Outline).on_press(move || cx.emit(ItineraryTimelineEvent::Add))
                )
        })
    })
}
