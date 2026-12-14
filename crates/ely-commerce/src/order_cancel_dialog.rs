//! 0661 OrderCancelDialog: cancelling an order in a dialog: the reason picked, what happens to the payment, and a cancel that asks again in place before it goes. (compose bb3b4726)

use ely_nsh_base::{DialogVariant, InlineConfirmVariant, Size, TextVariant, dialog, inline_confirm, radio_group, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OrderCancelDialog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OrderCancelDialogProps {
    /// Whether the dialog is up.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The order number.
    #[prop(default)]
    pub order: Prop<SharedString>,
    /// An outlined or alarm dialog.
    #[prop(default)]
    pub variant: Prop<OrderCancelDialogVariant>,
}

/// The looks of [`OrderCancelDialog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OrderCancelDialogVariant {
    /// An outlined dialog.
    #[default]
    Outline,
    /// A dialog ruled in the alarm color.
    Destructive,
}

/// What a [`OrderCancelDialog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OrderCancelDialogEvent {
    /// The order was cancelled for a reason.
    #[args(reason)]
    Cancel(u32),
    /// The dialog was closed.
    Close,
}

/// cancelling an order in a dialog: the reason picked, what happens to the payment, and a cancel that asks again in place before it goes.
#[component]
pub fn OrderCancelDialog(props: OrderCancelDialogProps, cx: Scope<OrderCancelDialogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let reason = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            dialog().open(props.open).size(Size::Small).title(Prop::bind(move || SharedString::from(copy::CC_TITLE().replace("{order}", &props.order.get()))))
                .variant(Prop::bind(move || match props.variant.get() { OrderCancelDialogVariant::Outline => DialogVariant::Outline, OrderCancelDialogVariant::Destructive => DialogVariant::Destructive }))
                .on_close(move || cx.emit(OrderCancelDialogEvent::Close))
                .child(
                    radio_group().label(copy::CC_REASON()).items(split(copy::CC_REASONS())).value(Prop::bind(move || reason.get())).on_change(move |i: &u32| reason.set(*i))
                )
                .child(
                    text().text(copy::CC_REFUND()).variant(TextVariant::Muted)
                )
                .child(
                    inline_confirm().action(copy::CC_ACTION()).prompt(copy::CC_PROMPT()).confirm(copy::CC_CONFIRM()).cancel(copy::CC_KEEP()).done(copy::CC_DONE()).variant(InlineConfirmVariant::Danger)
                        .on_confirm(move || cx.emit(OrderCancelDialogEvent::Cancel(reason.get())))
                )
        })
    })
}
