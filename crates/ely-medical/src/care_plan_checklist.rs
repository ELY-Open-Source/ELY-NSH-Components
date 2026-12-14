//! 0829 CarePlanChecklist: the steps of a care plan to tick off, each with a line of how, and a bar showing how much of the plan is done. (compose 3d84b62d)

use ely_nsh_base::{CheckboxGroupVariant, ProgressBarVariant, StackVariant, checkbox_group, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CarePlanChecklist`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CarePlanChecklistProps {
    /// The plan's steps.
    #[prop(default)]
    pub tasks: Prop<Vec<SharedString>>,
    /// How to do each.
    #[prop(default)]
    pub hints: Prop<Vec<SharedString>>,
    /// The steps already done.
    #[prop(default)]
    pub done: Prop<Vec<SharedString>>,
    /// Rows or cards.
    #[prop(default)]
    pub variant: Prop<CarePlanChecklistVariant>,
}

/// The looks of [`CarePlanChecklist`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CarePlanChecklistVariant {
    /// Rows.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`CarePlanChecklist`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CarePlanChecklistEvent {
    /// The done steps changed.
    #[args(done)]
    Change(Vec<String>),
}

/// the steps of a care plan to tick off, each with a line of how, and a bar showing how much of the plan is done.
#[component]
pub fn CarePlanChecklist(props: CarePlanChecklistProps, cx: Scope<CarePlanChecklistEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let ticked = signal(Vec::<String>::new());
            effect(move || ticked.set(props.done.with(|d| d.iter().map(|x| x.to_string()).collect())));
            let share = move || { let n = props.tasks.with(|t| t.len()); if n == 0 { 0.0 } else { ticked.with(|t| t.len()) as f64 / n as f64 * 100.0 } };
            stack().variant(StackVariant::Column)
                .child(
                    progress_bar().label(copy::CP_PROGRESS()).value(Prop::bind(share)).format(copy::CP_PERCENT()).variant(ProgressBarVariant::Cells)
                )
                .child(
                    checkbox_group().label(copy::CP_TITLE()).items(props.tasks).hints(props.hints).value(Prop::bind(move || ticked.with(|t| t.iter().map(|x| SharedString::from(x.clone())).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { CarePlanChecklistVariant::List => CheckboxGroupVariant::List, CarePlanChecklistVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| { ticked.set(v.clone()); cx.emit(CarePlanChecklistEvent::Change(v.clone())) })
                )
        })
    })
}
