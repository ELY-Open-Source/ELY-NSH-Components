//! 0549 PaymentSuccessAnimation: a payment gone through: a ring that sweeps full as it appears, the amount large, who was paid and when, then done. (compose 4b766c6f)

use ely_nsh_base::{ButtonVariant, HeadingVariant, ProgressRingVariant, Size, StackVariant, TextVariant, button, heading, progress_ring, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PaymentSuccessAnimation`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PaymentSuccessAnimationProps {
    /// The amount with its currency, as the caller writes it.
    #[prop(default)]
    pub amount: Prop<SharedString>,
    /// Who was paid.
    #[prop(default)]
    pub payee: Prop<SharedString>,
    /// When, as the caller writes it.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// Ticked or segmented ring.
    #[prop(default)]
    pub variant: Prop<PaymentSuccessAnimationVariant>,
    /// The ring's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`PaymentSuccessAnimation`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PaymentSuccessAnimationVariant {
    /// A ticked ring.
    #[default]
    Ticks,
    /// A segmented ring.
    Segments,
}

/// What a [`PaymentSuccessAnimation`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaymentSuccessAnimationEvent {
    /// The screen was closed.
    Done,
}

/// a payment gone through: a ring that sweeps full as it appears, the amount large, who was paid and when, then done.
#[component]
pub fn PaymentSuccessAnimation(props: PaymentSuccessAnimationProps, cx: Scope<PaymentSuccessAnimationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let swept = signal(0.0f64);
            effect(move || swept.set(100.0));
            stack().variant(StackVariant::Center)
                .child(
                    progress_ring().label(copy::OK_RING()).format(copy::OK_MARK()).value(Prop::bind(move || swept.get())).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { PaymentSuccessAnimationVariant::Ticks => ProgressRingVariant::Ticks, PaymentSuccessAnimationVariant::Segments => ProgressRingVariant::Segments }))
                )
                .child(
                    heading().text(props.amount).index(copy::OK_TITLE()).variant(HeadingVariant::Display)
                )
                .child(
                    text().variant(TextVariant::Muted)
                        .text(Prop::bind(move || SharedString::from(copy::OK_TO().replace("{payee}", &props.payee.get()).replace("{time}", &props.time.get()))))
                )
                .child(
                    button().label(copy::OK_DONE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(PaymentSuccessAnimationEvent::Done))
                )
        })
    })
}
