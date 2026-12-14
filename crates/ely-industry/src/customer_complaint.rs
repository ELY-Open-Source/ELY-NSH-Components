//! 2260 CustomerComplaint: a customer complaint: who raised it about which product, what they reported, where its handling stands, and a key to respond. (compose 0b56c0d9)

use ely_nsh_base::{CardVariant, Size, card, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CustomerComplaint`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CustomerComplaintProps {
    /// The customer.
    #[prop(default)]
    pub customer: Prop<SharedString>,
    /// The product.
    #[prop(default)]
    pub product: Prop<SharedString>,
    /// What they reported.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// 0 received, 1 contained, 2 analysed, 3 closed.
    #[prop(default)]
    pub stage: Prop<u32>,
    /// Outline, ink or rail card.
    #[prop(default)]
    pub variant: Prop<CustomerComplaintVariant>,
}

/// The looks of [`CustomerComplaint`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CustomerComplaintVariant {
    /// An outline card.
    #[default]
    Outline,
    /// An ink card.
    Ink,
    /// A rail card.
    Rail,
}

/// What a [`CustomerComplaint`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CustomerComplaintEvent {
    /// A response was started.
    Respond,
}

/// a customer complaint: who raised it about which product, what they reported, where its handling stands, and a key to respond.
#[component]
pub fn CustomerComplaint(props: CustomerComplaintProps, cx: Scope<CustomerComplaintEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.customer).body(props.text).meta(props.product).action(copy::CC_RESPOND())
                .variant(Prop::bind(move || match props.variant.get() { CustomerComplaintVariant::Outline => CardVariant::Outline, CustomerComplaintVariant::Ink => CardVariant::Ink, CustomerComplaintVariant::Rail => CardVariant::Rail }))
                .on_action(move || cx.emit(CustomerComplaintEvent::Respond))
                .child(
                    step_indicator().items(split(copy::CC_STAGES())).value(props.stage).step_label(copy::CC_STEP()).complete(copy::CC_COMPLETE()).current(copy::CC_CURRENT()).upcoming(copy::CC_UPCOMING()).size(Size::Small)
                )
        })
    })
}
