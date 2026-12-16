//! 2639 IncidentReview: reviewing an AI incident: the incident and its severity, what happened when, the follow-up actions to tick, and the lessons written down. (compose 20975926)

use ely_nsh_base::{HeadingVariant, Size, StackVariant, TextAreaVariant, TimelineVariant, checkbox_group, heading, stack, text_area, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IncidentReview`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IncidentReviewProps {
    /// The incident.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Its severity.
    #[prop(default)]
    pub severity: Prop<SharedString>,
    /// What happened, in order.
    #[prop(default)]
    pub events: Prop<Vec<SharedString>>,
    /// When each happened.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The follow-up actions.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// The actions done.
    #[prop(default)]
    pub done: Prop<Vec<SharedString>>,
    /// A rail or a ledger.
    #[prop(default)]
    pub variant: Prop<IncidentReviewVariant>,
}

/// The looks of [`IncidentReview`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IncidentReviewVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`IncidentReview`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IncidentReviewEvent {
    /// Actions were ticked.
    #[args(done)]
    Change(Vec<String>),
    /// The lessons were edited.
    #[args(lessons)]
    Lessons(String),
}

/// reviewing an AI incident: the incident and its severity, what happened when, the follow-up actions to tick, and the lessons written down.
#[component]
pub fn IncidentReview(props: IncidentReviewProps, cx: Scope<IncidentReviewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.title).index(props.severity).variant(HeadingVariant::Title)
                )
                .child(
                    timeline().label(copy::IR_TIMELINE()).events(props.events).times(props.times).now(copy::IR_RESOLVED()).current(Prop::bind(move || props.events.with(|e| e.len().saturating_sub(1)) as u32))
                        .variant(Prop::bind(move || match props.variant.get() { IncidentReviewVariant::Rail => TimelineVariant::Rail, IncidentReviewVariant::Ledger => TimelineVariant::Ledger }))
                )
                .child(
                    checkbox_group().label(copy::IR_ACTIONS()).items(props.actions).value(props.done).size(Size::Small).on_change(move |v: &Vec<String>| cx.emit(IncidentReviewEvent::Change(v.clone())))
                )
                .child(
                    text_area().label(copy::IR_LESSONS()).placeholder(copy::IR_HINT()).max(2000u32).variant(TextAreaVariant::Grow).on_change(move |v: &String| cx.emit(IncidentReviewEvent::Lessons(v.clone())))
                )
        })
    })
}
