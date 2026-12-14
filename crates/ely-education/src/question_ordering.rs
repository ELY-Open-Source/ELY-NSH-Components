//! 0975 QuestionOrdering: putting steps in order: the steps in their current order, each with keys to move it up or down, a key that checks the order, and the count in the right place. (compose 0ca0a536)

use ely_nsh_base::{ButtonVariant, HeadingVariant, IconButtonVariant, IconGlyph, Size, StackVariant, TextVariant, button, heading, icon_button, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QuestionOrdering`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QuestionOrderingProps {
    /// Where it sits.
    #[prop(default)]
    pub progress: Prop<SharedString>,
    /// What to order.
    #[prop(default)]
    pub question: Prop<SharedString>,
    /// The steps in the right order; they start shuffled.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// Outline or quiet keys.
    #[prop(default)]
    pub variant: Prop<QuestionOrderingVariant>,
}

/// The looks of [`QuestionOrdering`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QuestionOrderingVariant {
    /// Outlined keys.
    #[default]
    Outline,
    /// Quiet keys.
    Quiet,
}

/// What a [`QuestionOrdering`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuestionOrderingEvent {
    /// The order was checked; how many were in place.
    #[args(order, right)]
    Answer(Vec<u32>, u32),
}

/// putting steps in order: the steps in their current order, each with keys to move it up or down, a key that checks the order, and the count in the right place.
#[component]
pub fn QuestionOrdering(props: QuestionOrderingProps, cx: Scope<QuestionOrderingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let order = signal(Vec::<u32>::new());
            let checked = signal(false);
            effect(move || { let n = props.steps.with(|s| s.len() as u32); order.set((0..n).map(|i| (i + 1) % n).collect()) });
            let right = move || order.with(|o| o.iter().enumerate().filter(|(i, x)| *i as u32 == **x).count() as u32);
            let shift = move |i: usize, up: bool| order.update(|o| { let j = if up { i.checked_sub(1) } else { (i + 1 < o.len()).then_some(i + 1) }; if let Some(j) = j { o.swap(i, j) } });
            let rows = dynamic(move || {
                let look = match props.variant.get() { QuestionOrderingVariant::Outline => IconButtonVariant::Outline, QuestionOrderingVariant::Quiet => IconButtonVariant::Quiet };
                let steps = props.steps.get();
                let n = order.with(|o| o.len());
                stack().variant(StackVariant::Column)
                    .children(order.get().into_iter().enumerate().map(move |(i, s)| stack().variant(StackVariant::Row)
                        .child(text().text(SharedString::from(format!("{}. {}", i + 1, steps.get(s as usize).cloned().unwrap_or_default()))).variant(TextVariant::Body))
                        .child(icon_button().glyph(IconGlyph::ChevronUp).label(copy::QO_UP()).variant(look).size(Size::Small).disabled(i == 0).on_press(move || shift(i, true)))
                        .child(icon_button().glyph(IconGlyph::ChevronDown).label(copy::QO_DOWN()).variant(look).size(Size::Small).disabled(i + 1 == n).on_press(move || shift(i, false)))))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.question).index(props.progress).variant(HeadingVariant::Section)
                )
                .child(
                    rows
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::QO_CHECK()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || checked.get()))
                                .on_press(move || { checked.set(true); cx.emit(QuestionOrderingEvent::Answer(order.get(), right())) })
                        )
                        .child(
                            text().text(Prop::bind(move || SharedString::from(if checked.get() { copy::QO_SCORE().replace("{n}", &right().to_string()).replace("{total}", &order.with(|o| o.len()).to_string()) } else { String::new() }))).variant(TextVariant::Muted)
                        )
                )
        })
    })
}
