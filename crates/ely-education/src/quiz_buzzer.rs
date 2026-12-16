//! 0954 QuizBuzzer: first to answer: the question, one big buzzer key, the place the learner buzzed in on a digit window, and who buzzed in and when, in order. (compose 06b0671c)

use ely_nsh_base::{BlockquoteVariant, ButtonVariant, DescriptionListVariant, SegmentDisplayVariant, Size, StackVariant, blockquote, button, description_list, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QuizBuzzer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QuizBuzzerProps {
    /// The question being raced.
    #[prop(default)]
    pub question: Prop<SharedString>,
    /// Who has buzzed, first first.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// How long after the question each buzzed.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Lit or liquid-crystal digits.
    #[prop(default)]
    pub variant: Prop<QuizBuzzerVariant>,
}

/// The looks of [`QuizBuzzer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QuizBuzzerVariant {
    /// Lit digits.
    #[default]
    Led,
    /// Liquid-crystal digits.
    Lcd,
}

/// What a [`QuizBuzzer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuizBuzzerEvent {
    /// The learner buzzed in.
    Buzz,
}

/// first to answer: the question, one big buzzer key, the place the learner buzzed in on a digit window, and who buzzed in and when, in order.
#[component]
pub fn QuizBuzzer(props: QuizBuzzerProps, cx: Scope<QuizBuzzerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let place = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    blockquote().text(props.question).cite(copy::QB_ROUND()).variant(BlockquoteVariant::Rail)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::QB_BUZZ()).variant(ButtonVariant::Primary).size(Size::Large).disabled(Prop::bind(move || place.get() > 0))
                                .on_press(move || { place.set(props.names.with(|n| n.len() as u32) + 1); cx.emit(QuizBuzzerEvent::Buzz) })
                        )
                        .child(
                            segment_display().label(copy::QB_PLACE()).value(Prop::bind(move || SharedString::from(if place.get() == 0 { "--".to_string() } else { place.get().to_string() }))).places(2)
                                .variant(Prop::bind(move || match props.variant.get() { QuizBuzzerVariant::Led => SegmentDisplayVariant::Led, QuizBuzzerVariant::Lcd => SegmentDisplayVariant::Lcd }))
                        )
                )
                .child(
                    description_list().title(copy::QB_ORDER()).terms(props.names).details(props.times).variant(DescriptionListVariant::Rows)
                )
        })
    })
}
