//! 2549 PlanChecklist: the agent's plan: a ring for the share done, each step to tick, and a key to approve the plan. (compose 56501100)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, Size, StackVariant, button, checkbox_group, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PlanChecklist`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PlanChecklistProps {
    /// Each step.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// The steps done.
    #[prop(default)]
    pub done: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<PlanChecklistVariant>,
}

/// The looks of [`PlanChecklist`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PlanChecklistVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`PlanChecklist`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PlanChecklistEvent {
    /// Steps were ticked.
    #[args(done)]
    Change(Vec<String>),
    /// The plan was approved.
    Approve,
}

/// the agent's plan: a ring for the share done, each step to tick, and a key to approve the plan.
#[component]
pub fn PlanChecklist(props: PlanChecklistProps, cx: Scope<PlanChecklistEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    progress_ring().label(copy::PL_DONE()).format(copy::PL_PERCENT()).size(Size::Small)
                        .value(Prop::bind(move || { let n = props.steps.with(|s| s.len()) as f64; if n <= 0.0 { 0.0 } else { props.done.with(|d| d.len()) as f64 / n * 100.0 } }))
                )
                .child(
                    checkbox_group().label(copy::PL_TITLE()).items(props.steps).value(props.done)
                        .variant(Prop::bind(move || match props.variant.get() { PlanChecklistVariant::List => CheckboxGroupVariant::List, PlanChecklistVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| cx.emit(PlanChecklistEvent::Change(v.clone())))
                )
                .child(
                    button().label(copy::PL_APPROVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(PlanChecklistEvent::Approve))
                )
        })
    })
}
