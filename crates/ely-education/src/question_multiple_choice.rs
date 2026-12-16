//! 0971 QuestionMultipleChoice: a question with one right answer: where it sits in the test, the question, the choices, a key that checks the pick, and whether it was right with the reason. (compose 06b0671c)

use ely_nsh_base::{AlertVariant, ButtonVariant, CaptionVariant, RadioGroupVariant, StackVariant, alert, button, caption, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QuestionMultipleChoice`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QuestionMultipleChoiceProps {
    /// Where it sits, `Question 3 of 10`.
    #[prop(default)]
    pub progress: Prop<SharedString>,
    /// The question.
    #[prop(default)]
    pub question: Prop<SharedString>,
    /// The choices.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// The right choice.
    #[prop(default)]
    pub answer: Prop<u32>,
    /// Why that choice is right.
    #[prop(default)]
    pub reason: Prop<SharedString>,
    /// List or cards.
    #[prop(default)]
    pub variant: Prop<QuestionMultipleChoiceVariant>,
}

/// The looks of [`QuestionMultipleChoice`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QuestionMultipleChoiceVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`QuestionMultipleChoice`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuestionMultipleChoiceEvent {
    /// A choice was checked.
    #[args(choice, right)]
    Answer(u32, bool),
}

/// a question with one right answer: where it sits in the test, the question, the choices, a key that checks the pick, and whether it was right with the reason.
#[component]
pub fn QuestionMultipleChoice(props: QuestionMultipleChoiceProps, cx: Scope<QuestionMultipleChoiceEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pick = signal(None::<u32>);
            let checked = signal(false);
            let right = move || pick.get() == Some(props.answer.get());
            stack().variant(StackVariant::Column)
                .child(
                    caption().text(props.question).index(props.progress).variant(CaptionVariant::Figure)
                )
                .child(
                    radio_group().label(props.question).items(props.options).value(Prop::bind(move || pick.get().unwrap_or(u32::MAX))).disabled(Prop::bind(move || checked.get()))
                        .variant(Prop::bind(move || match props.variant.get() { QuestionMultipleChoiceVariant::List => RadioGroupVariant::List, QuestionMultipleChoiceVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| pick.set(Some(*i)))
                )
                .child(
                    button().label(copy::MC_CHECK()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || pick.get().is_none() || checked.get()))
                        .on_press(move || { checked.set(true); cx.emit(QuestionMultipleChoiceEvent::Answer(pick.get().unwrap_or(0), right())) })
                )
                .child(
                    alert().title(Prop::bind(move || SharedString::from(if !checked.get() { SharedString::default() } else if right() { copy::MC_RIGHT() } else { copy::MC_WRONG() }))).body(Prop::bind(move || if checked.get() { props.reason.get() } else { SharedString::default() }))
                        .variant(Prop::bind(move || if right() { AlertVariant::Success } else { AlertVariant::Danger }))
                )
        })
    })
}
