//! 1057 OnboardingChecklist: the first things to do in a new account: a cell bar of how many are done over ticked tasks with a hint each, and a key to hide the list. (compose 3f0af7ff)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, PanelVariant, ProgressBarVariant, Size, button, checkbox_group, panel, progress_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OnboardingChecklist`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OnboardingChecklistProps {
    /// The tasks.
    #[prop(default)]
    pub tasks: Prop<Vec<SharedString>>,
    /// A line under each task.
    #[prop(default)]
    pub hints: Prop<Vec<SharedString>>,
    /// The tasks done to start with.
    #[prop(default)]
    pub done: Prop<Vec<u32>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<OnboardingChecklistVariant>,
}

/// The looks of [`OnboardingChecklist`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OnboardingChecklistVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`OnboardingChecklist`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OnboardingChecklistEvent {
    /// The tasks done changed.
    #[args(done)]
    Change(Vec<u32>),
    /// Hiding the list was asked for.
    Hide,
}

/// the first things to do in a new account: a cell bar of how many are done over ticked tasks with a hint each, and a key to hide the list.
#[component]
pub fn OnboardingChecklist(props: OnboardingChecklistProps, cx: Scope<OnboardingChecklistEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let ticked = signal(None::<Vec<u32>>);
            let done = move || ticked.get().unwrap_or_else(|| props.done.get());
            let total = move || props.tasks.with(|t| t.len());
            panel().title(copy::OC_TITLE()).variant(PanelVariant::Ruled)
                .meta(Prop::bind(move || SharedString::from(copy::OC_COUNT().replace("{n}", &done().len().to_string()).replace("{total}", &total().to_string()))))
                .child(
                    progress_bar().label(copy::OC_PROGRESS()).format(copy::OC_FORMAT()).variant(ProgressBarVariant::Cells).size(Size::Small)
                        .value(Prop::bind(move || if total() > 0 { done().len() as f64 / total() as f64 * 100.0 } else { 0.0 }))
                )
                .child(
                    checkbox_group().label(copy::OC_TASKS()).items(props.tasks).hints(props.hints)
                        .value(Prop::bind(move || props.tasks.with(|t| done().into_iter().filter_map(|i| t.get(i as usize).cloned()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { OnboardingChecklistVariant::List => CheckboxGroupVariant::List, OnboardingChecklistVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| { let picked = props.tasks.with(|t| t.iter().enumerate().filter(|(_, x)| v.iter().any(|s| s.as_str() == x.as_ref())).map(|(i, _)| i as u32).collect::<Vec<_>>()); ticked.set(Some(picked.clone())); cx.emit(OnboardingChecklistEvent::Change(picked)) })
                )
                .child(
                    button().label(copy::OC_HIDE()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(OnboardingChecklistEvent::Hide))
                )
        })
    })
}
