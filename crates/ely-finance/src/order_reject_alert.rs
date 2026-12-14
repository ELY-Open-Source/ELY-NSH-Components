//! 0397 OrderRejectAlert: a rejected order as a danger alert with the broker's reason and code, editing the order one press away. (compose b5d59089)

use ely_nsh_base::{AlertVariant, StackVariant, TextVariant, alert, code, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OrderRejectAlert`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OrderRejectAlertProps {
    /// Why it was rejected, as the broker says it.
    #[prop(default)]
    pub reason: Prop<SharedString>,
    /// The reject code.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// Danger or warning.
    #[prop(default)]
    pub variant: Prop<OrderRejectAlertVariant>,
}

/// The looks of [`OrderRejectAlert`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OrderRejectAlertVariant {
    /// A rejection.
    #[default]
    Danger,
    /// A soft rejection the order can retry.
    Warning,
}

/// What a [`OrderRejectAlert`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OrderRejectAlertEvent {
    /// Editing the order was asked for.
    Edit,
    /// It was dismissed.
    Dismiss,
}

/// a rejected order as a danger alert with the broker's reason and code, editing the order one press away.
#[component]
pub fn OrderRejectAlert(props: OrderRejectAlertProps, cx: Scope<OrderRejectAlertEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    alert().title(copy::OR_TITLE()).body(props.reason).action(copy::OR_EDIT()).dismiss(copy::OR_DISMISS())
                        .variant(Prop::bind(move || match props.variant.get() { OrderRejectAlertVariant::Danger => AlertVariant::Danger, OrderRejectAlertVariant::Warning => AlertVariant::Warning }))
                        .on_action(move || cx.emit(OrderRejectAlertEvent::Edit))
                        .on_dismiss(move || cx.emit(OrderRejectAlertEvent::Dismiss))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text().text(copy::OR_CODE()).variant(TextVariant::Muted)
                        )
                        .child(
                            code().text(props.code)
                        )
                )
        })
    })
}
