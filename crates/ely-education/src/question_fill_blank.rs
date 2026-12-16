//! 0973 QuestionFillBlank: a sentence with gaps: the text runs with a field in each gap, a key checks them, and each wrong gap shows its answer under it. (compose 06b0671c)

use ely_nsh_base::{ButtonVariant, CaptionVariant, Size, StackVariant, TextVariant, button, caption, stack, text, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QuestionFillBlank`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QuestionFillBlankProps {
    /// Where it sits, `Question 5 of 10`.
    #[prop(default)]
    pub progress: Prop<SharedString>,
    /// The text around the gaps; a gap sits between each two parts.
    #[prop(default)]
    pub parts: Prop<Vec<SharedString>>,
    /// Each gap's answer.
    #[prop(default)]
    pub answers: Prop<Vec<SharedString>>,
    /// Body or card text.
    #[prop(default)]
    pub variant: Prop<QuestionFillBlankVariant>,
}

/// The looks of [`QuestionFillBlank`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QuestionFillBlankVariant {
    /// Body text.
    #[default]
    Body,
    /// Card text.
    Card,
}

/// What a [`QuestionFillBlank`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuestionFillBlankEvent {
    /// The gaps were checked; how many were right.
    #[args(gaps, right)]
    Answer(Vec<String>, u32),
}

/// a sentence with gaps: the text runs with a field in each gap, a key checks them, and each wrong gap shows its answer under it.
#[component]
pub fn QuestionFillBlank(props: QuestionFillBlankProps, cx: Scope<QuestionFillBlankEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let given = signal(Vec::<String>::new());
            let checked = signal(false);
            effect(move || given.set(vec![String::new(); props.answers.with(|a| a.len())]));
            let right = move |i: usize| props.answers.with(|a| given.with(|g| a.get(i).is_some_and(|x| g.get(i).is_some_and(|y| y.trim().eq_ignore_ascii_case(x.trim())))));
            let sentence = dynamic(move || {
                let look = match props.variant.get() { QuestionFillBlankVariant::Body => TextVariant::Body, QuestionFillBlankVariant::Card => TextVariant::Card };
                let parts = props.parts.get();
                let gaps = props.answers.with(|a| a.len());
                let done = checked.get();
                stack().variant(StackVariant::Row)
                    .children(parts.into_iter().enumerate().map(move |(i, p)| {
                        stack().variant(StackVariant::Row)
                            .child(text().text(p).variant(look))
                            .children((i < gaps).then(|| text_field().label(SharedString::from(copy::FB_GAP().replace("{n}", &(i + 1).to_string()))).size(Size::Small).disabled(done)
                                .invalid(done && !right(i))
                                .hint(if done && !right(i) { SharedString::from(copy::FB_WAS().replace("{answer}", &props.answers.with(|a| a[i].to_string()))) } else { SharedString::default() })
                                .on_change(move |v: &String| given.update(|g| { if let Some(x) = g.get_mut(i) { *x = v.clone() } }))))
                    }))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    caption().text(copy::FB_TASK()).index(props.progress).variant(CaptionVariant::Figure)
                )
                .child(
                    sentence
                )
                .child(
                    button().label(copy::FB_CHECK()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || checked.get()))
                        .on_press(move || { checked.set(true); let n = props.answers.with(|a| (0..a.len()).filter(|i| right(*i)).count() as u32); cx.emit(QuestionFillBlankEvent::Answer(given.get(), n)) })
                )
        })
    })
}
