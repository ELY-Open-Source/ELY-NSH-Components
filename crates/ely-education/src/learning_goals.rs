//! 1037 LearningGoals: goals a learner sets: the share met on a ring, the goals to tick as they are met with their target dates, and a field to add a new one. (compose 06b0671c)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, ProgressRingVariant, Size, StackVariant, button, checkbox_group, progress_ring, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LearningGoals`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LearningGoalsProps {
    /// The goals.
    #[prop(default)]
    pub goals: Prop<Vec<SharedString>>,
    /// Each goal's target date.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// The goals met.
    #[prop(default)]
    pub met: Prop<Vec<SharedString>>,
    /// List or cards.
    #[prop(default)]
    pub variant: Prop<LearningGoalsVariant>,
}

/// The looks of [`LearningGoals`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LearningGoalsVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`LearningGoals`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LearningGoalsEvent {
    /// The goals met changed.
    #[args(goals)]
    Met(Vec<String>),
    /// A goal was added.
    #[args(goal)]
    Add(String),
}

/// goals a learner sets: the share met on a ring, the goals to tick as they are met with their target dates, and a field to add a new one.
#[component]
pub fn LearningGoals(props: LearningGoalsProps, cx: Scope<LearningGoalsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let met = signal(Vec::<String>::new());
            let draft = signal(String::new());
            effect(move || met.set(props.met.with(|m| m.iter().map(|x| x.to_string()).collect())));
            let share = move || { let n = props.goals.with(|g| g.len()); if n == 0 { 0.0 } else { met.with(|m| m.len()) as f64 / n as f64 * 100.0 } };
            stack().variant(StackVariant::Column)
                .child(
                    progress_ring().label(copy::LG_MET()).value(Prop::bind(share)).format(copy::LG_FORMAT()).variant(ProgressRingVariant::Segments)
                )
                .child(
                    checkbox_group().label(copy::LG_LABEL()).items(props.goals).hints(props.dates).value(Prop::bind(move || met.with(|m| m.iter().map(|s| SharedString::from(s.clone())).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { LearningGoalsVariant::List => CheckboxGroupVariant::List, LearningGoalsVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| { met.set(v.clone()); cx.emit(LearningGoalsEvent::Met(v.clone())) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text_field().label(copy::LG_NEW()).placeholder(copy::LG_HINT()).size(Size::Small).on_change(move |v: &String| draft.set(v.clone()))
                        )
                        .child(
                            button().label(copy::LG_ADD()).variant(ButtonVariant::Outline).size(Size::Small).disabled(Prop::bind(move || draft.with(|d| d.trim().is_empty())))
                                .on_press(move || cx.emit(LearningGoalsEvent::Add(draft.with(|d| d.trim().to_string()))))
                        )
                )
        })
    })
}
