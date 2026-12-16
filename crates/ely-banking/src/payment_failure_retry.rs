//! 0550 PaymentFailureRetry: a payment that failed: why in a red alert, what to try listed, retried with a busy key or paid another way; the error code under it. (compose e926d1c2)

use ely_nsh_base::{AlertVariant, ButtonVariant, ListVariant, LoadingButtonVariant, Size, StackVariant, TextVariant, alert, button, list, loading_button, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PaymentFailureRetry`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PaymentFailureRetryProps {
    /// Why it failed.
    #[prop(default)]
    pub reason: Prop<SharedString>,
    /// The error code.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// Danger or warning alert.
    #[prop(default)]
    pub variant: Prop<PaymentFailureRetryVariant>,
}

/// The looks of [`PaymentFailureRetry`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PaymentFailureRetryVariant {
    /// A danger alert.
    #[default]
    Danger,
    /// A warning alert.
    Warning,
}

/// What a [`PaymentFailureRetry`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaymentFailureRetryEvent {
    /// Trying again was asked for.
    Retry,
    /// Another method was asked for.
    Change,
}

/// a payment that failed: why in a red alert, what to try listed, retried with a busy key or paid another way; the error code under it.
#[component]
pub fn PaymentFailureRetry(props: PaymentFailureRetryProps, cx: Scope<PaymentFailureRetryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let busy = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    alert().title(copy::PF_TITLE()).body(props.reason)
                        .variant(Prop::bind(move || match props.variant.get() { PaymentFailureRetryVariant::Danger => AlertVariant::Danger, PaymentFailureRetryVariant::Warning => AlertVariant::Warning }))
                )
                .child(
                    list().label(copy::PF_TRY()).items(split(copy::PF_FIXES())).variant(ListVariant::Index).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            loading_button().label(copy::PF_RETRY()).variant(LoadingButtonVariant::Primary).loading(Prop::bind(move || busy.get()))
                                .on_press(move || { busy.set(true); cx.emit(PaymentFailureRetryEvent::Retry) })
                        )
                        .child(
                            button().label(copy::PF_CHANGE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(PaymentFailureRetryEvent::Change))
                        )
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::PF_CODE().replace("{code}", &props.code.get()))))
                )
        })
    })
}
