//! 0976 QuestionEssay: a written answer: the question, a box that grows as the answer is written, the word count against the asked range, and keys to save a draft or hand it in once it is long enough. (compose 0ca0a536)

use ely_nsh_base::{ButtonVariant, HeadingVariant, Size, StackVariant, TextAreaVariant, button, heading, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QuestionEssay`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QuestionEssayProps {
    /// Where it sits.
    #[prop(default)]
    pub progress: Prop<SharedString>,
    /// The question.
    #[prop(default)]
    pub question: Prop<SharedString>,
    /// The saved draft.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The fewest words asked for.
    #[prop(default)]
    pub least: Prop<u32>,
    /// The most words asked for.
    #[prop(default)]
    pub most: Prop<u32>,
    /// Growing or fixed box.
    #[prop(default)]
    pub variant: Prop<QuestionEssayVariant>,
}

/// The looks of [`QuestionEssay`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QuestionEssayVariant {
    /// A growing box.
    #[default]
    Grow,
    /// A fixed box.
    Fixed,
}

/// What a [`QuestionEssay`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuestionEssayEvent {
    /// A draft was saved.
    #[args(text)]
    Save(String),
    /// The answer was handed in.
    #[args(text)]
    Submit(String),
}

/// a written answer: the question, a box that grows as the answer is written, the word count against the asked range, and keys to save a draft or hand it in once it is long enough.
#[component]
pub fn QuestionEssay(props: QuestionEssayProps, cx: Scope<QuestionEssayEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let draft = signal(String::new());
            effect(move || draft.set(props.value.get().to_string()));
            let words = move || draft.with(|d| d.split_whitespace().count() as u32);
            let count = move || SharedString::from(copy::QE_COUNT().replace("{n}", &words().to_string()).replace("{least}", &props.least.get().to_string()).replace("{most}", &props.most.get().to_string()));
            let fits = move || { let n = words(); n >= props.least.get() && n <= props.most.get() };
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.question).index(props.progress).variant(HeadingVariant::Section)
                )
                .child(
                    text_area().label(copy::QE_ANSWER()).value(props.value).placeholder(copy::QE_HINT()).hint(Prop::bind(count)).invalid(Prop::bind(move || words() > props.most.get()))
                        .variant(Prop::bind(move || match props.variant.get() { QuestionEssayVariant::Grow => TextAreaVariant::Grow, QuestionEssayVariant::Fixed => TextAreaVariant::Fixed }))
                        .on_change(move |v: &String| draft.set(v.clone()))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::QE_SAVE()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(QuestionEssayEvent::Save(draft.get())))
                        )
                        .child(
                            button().label(copy::QE_SUBMIT()).variant(ButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || !fits())).on_press(move || cx.emit(QuestionEssayEvent::Submit(draft.get())))
                        )
                )
        })
    })
}
