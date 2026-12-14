//! 2554 StepRetry: a failed step: the step and its error, the attempts made of the most allowed, a retry key that asks first, and a key to skip it. (compose 56501100)

use ely_nsh_base::{AlertVariant, ButtonVariant, CounterVariant, InlineConfirmVariant, Size, StackVariant, alert, button, counter, inline_confirm, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StepRetry`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StepRetryProps {
    /// The step.
    #[prop(default)]
    pub step: Prop<SharedString>,
    /// What went wrong.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// Attempts made.
    #[prop(default)]
    pub attempt: Prop<u32>,
    /// The most attempts allowed.
    #[prop(default)]
    pub max: Prop<u32>,
    /// Danger or plain.
    #[prop(default)]
    pub variant: Prop<StepRetryVariant>,
}

/// The looks of [`StepRetry`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StepRetryVariant {
    /// Danger.
    #[default]
    Danger,
    /// Plain.
    Plain,
}

/// What a [`StepRetry`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StepRetryEvent {
    /// Retry was confirmed.
    Retry,
    /// Skip was pressed.
    Skip,
}

/// a failed step: the step and its error, the attempts made of the most allowed, a retry key that asks first, and a key to skip it.
#[component]
pub fn StepRetry(props: StepRetryProps, cx: Scope<StepRetryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    alert().title(props.step).body(props.error).variant(AlertVariant::Danger)
                )
                .child(
                    counter().places(2u32).value(props.attempt).variant(CounterVariant::Cells).size(Size::Small)
                        .label(Prop::bind(move || SharedString::from(copy::SR_ATTEMPTS().replace("{max}", &props.max.get().to_string()))))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            inline_confirm().action(copy::SR_RETRY()).prompt(copy::SR_ASK()).confirm(copy::SR_YES()).cancel(copy::SR_NO()).done(copy::SR_DONE()).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { StepRetryVariant::Danger => InlineConfirmVariant::Danger, StepRetryVariant::Plain => InlineConfirmVariant::Plain }))
                                .on_confirm(move || cx.emit(StepRetryEvent::Retry))
                        )
                        .child(
                            button().label(copy::SR_SKIP()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(StepRetryEvent::Skip))
                        )
                )
        })
    })
}
