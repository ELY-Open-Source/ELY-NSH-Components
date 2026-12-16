//! 0974 QuestionMatching: pairing two lists: each item on the left with a menu of the right-hand matches, a key that checks the pairs, and the count matched correctly. (compose 06b0671c)

use ely_nsh_base::{ButtonVariant, CaptionVariant, SelectItem, SelectVariant, Size, StackVariant, TextVariant, button, caption, select, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QuestionMatching`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QuestionMatchingProps {
    /// Where it sits.
    #[prop(default)]
    pub progress: Prop<SharedString>,
    /// The left-hand items.
    #[prop(default)]
    pub prompts: Prop<Vec<SharedString>>,
    /// The right-hand matches, shuffled.
    #[prop(default)]
    pub matches: Prop<Vec<SharedString>>,
    /// Each item's right match.
    #[prop(default)]
    pub answers: Prop<Vec<u32>>,
    /// Outline or quiet menus.
    #[prop(default)]
    pub variant: Prop<QuestionMatchingVariant>,
}

/// The looks of [`QuestionMatching`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QuestionMatchingVariant {
    /// Outlined menus.
    #[default]
    Outline,
    /// Quiet menus.
    Quiet,
}

/// What a [`QuestionMatching`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuestionMatchingEvent {
    /// The pairs were checked; how many were right.
    #[args(pairs, right)]
    Answer(Vec<u32>, u32),
}

/// pairing two lists: each item on the left with a menu of the right-hand matches, a key that checks the pairs, and the count matched correctly.
#[component]
pub fn QuestionMatching(props: QuestionMatchingProps, cx: Scope<QuestionMatchingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pairs = signal(Vec::<Option<u32>>::new());
            let checked = signal(false);
            effect(move || pairs.set(vec![None; props.prompts.with(|p| p.len())]));
            let right = move || props.answers.with(|a| pairs.with(|p| p.iter().zip(a).filter(|(x, y)| **x == Some(**y)).count() as u32));
            let rows = dynamic(move || {
                let look = match props.variant.get() { QuestionMatchingVariant::Outline => SelectVariant::Outline, QuestionMatchingVariant::Quiet => SelectVariant::Quiet };
                let items = props.matches.get().into_iter().enumerate().map(|(i, m)| SelectItem::new(i.to_string(), m)).collect::<Vec<_>>();
                stack().variant(StackVariant::Column)
                    .children(props.prompts.get().into_iter().enumerate().map(move |(i, p)| select().label(p).items(items.clone()).placeholder(copy::QM_PICK()).clear(copy::QM_CLEAR()).variant(look).size(Size::Small)
                        .on_change(move |v: &String| pairs.update(|x| { if let Some(s) = x.get_mut(i) { *s = v.parse().ok() } }))))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    caption().text(copy::QM_TASK()).index(props.progress).variant(CaptionVariant::Figure)
                )
                .child(
                    rows
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::QM_CHECK()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || checked.get() || pairs.with(|p| p.iter().any(|x| x.is_none()))))
                                .on_press(move || { checked.set(true); cx.emit(QuestionMatchingEvent::Answer(pairs.with(|p| p.iter().map(|x| x.unwrap_or(0)).collect()), right())) })
                        )
                        .child(
                            text().text(Prop::bind(move || SharedString::from(if checked.get() { copy::QM_SCORE().replace("{n}", &right().to_string()).replace("{total}", &props.prompts.with(|p| p.len()).to_string()) } else { String::new() }))).variant(TextVariant::Muted)
                        )
                )
        })
    })
}
