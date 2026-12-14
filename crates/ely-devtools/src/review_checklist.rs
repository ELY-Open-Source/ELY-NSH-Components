//! 1169 ReviewChecklist: a reviewer's checklist: a ring of how much is ticked, the points to check with a hint each, a note, and keys to approve once all are ticked or to ask for changes. (compose 849b3d11)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, Size, StackVariant, button, checkbox_group, progress_ring, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReviewChecklist`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReviewChecklistProps {
    /// The points to check.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// A hint under each point.
    #[prop(default)]
    pub hints: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<ReviewChecklistVariant>,
}

/// The looks of [`ReviewChecklist`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReviewChecklistVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`ReviewChecklist`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReviewChecklistEvent {
    /// The review was approved with this note.
    #[args(note)]
    Approve(String),
    /// Changes were asked for with this note.
    #[args(note)]
    Changes(String),
}

/// a reviewer's checklist: a ring of how much is ticked, the points to check with a hint each, a note, and keys to approve once all are ticked or to ask for changes.
#[component]
pub fn ReviewChecklist(props: ReviewChecklistProps, cx: Scope<ReviewChecklistEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let done = signal(Vec::<SharedString>::new());
            let note = signal(String::new());
            let all = move || props.items.with(|i| !i.is_empty() && done.with(|d| i.iter().all(|x| d.contains(x))));
            let share = move || props.items.with(|i| if i.is_empty() { 0.0 } else { done.with(|d| d.len()) as f64 * 100.0 / i.len() as f64 });
            stack().variant(StackVariant::Column)
                .child(
                    progress_ring().label(copy::RL_DONE()).value(Prop::bind(share)).format(copy::RL_FORMAT()).size(Size::Small)
                )
                .child(
                    checkbox_group().label(copy::RL_LABEL()).items(props.items).hints(props.hints).value(Prop::bind(move || done.get())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ReviewChecklistVariant::List => CheckboxGroupVariant::List, ReviewChecklistVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| done.set(v.iter().map(|x| SharedString::from(x.clone())).collect()))
                )
                .child(
                    text_area().label(copy::RL_NOTE()).placeholder(copy::RL_NOTE_HINT()).max(500).on_change(move |v: &String| note.set(v.clone()))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::RL_CHANGES()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(ReviewChecklistEvent::Changes(note.get())))
                        )
                        .child(
                            button().label(copy::RL_APPROVE()).variant(ButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || !all())).on_press(move || cx.emit(ReviewChecklistEvent::Approve(note.get())))
                        )
                )
        })
    })
}
