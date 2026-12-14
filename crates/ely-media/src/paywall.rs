//! 1971 Paywall: where a story stops for readers without a plan: the free stories left this month, what a plan gives, the subscribe key and a sign-in link. (compose 91068e5b)

use ely_nsh_base::{DescriptionListVariant, EmptyStateVariant, LinkVariant, StackVariant, description_list, empty_state, link, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`Paywall`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PaywallProps {
    /// Free stories left this month.
    #[prop(default)]
    pub left: Prop<u32>,
    /// What a plan gives.
    #[prop(default)]
    pub benefits: Prop<Vec<SharedString>>,
    /// The plan's price.
    #[prop(default)]
    pub price: Prop<SharedString>,
    /// A plate or inline.
    #[prop(default)]
    pub variant: Prop<PaywallVariant>,
}

/// The looks of [`Paywall`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PaywallVariant {
    /// A plate.
    #[default]
    Plate,
    /// Inline.
    Inline,
}

/// What a [`Paywall`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaywallEvent {
    /// The subscribe key was pressed.
    Subscribe,
    /// The sign-in link was pressed.
    SignIn,
}

/// where a story stops for readers without a plan: the free stories left this month, what a plan gives, the subscribe key and a sign-in link.
#[component]
pub fn Paywall(props: PaywallProps, cx: Scope<PaywallEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    empty_state().title(copy::PW_TITLE()).action(copy::PW_SUBSCRIBE())
                        .body(Prop::bind(move || SharedString::from(copy::PW_LEFT().replace("{n}", &props.left.get().to_string()))))
                        .variant(Prop::bind(move || match props.variant.get() { PaywallVariant::Plate => EmptyStateVariant::Plate, PaywallVariant::Inline => EmptyStateVariant::Inline }))
                        .on_action(move || cx.emit(PaywallEvent::Subscribe))
                )
                .child(
                    description_list().title(Prop::bind(move || SharedString::from(copy::PW_PRICE().replace("{price}", &props.price.get())))).terms(props.benefits).details(Prop::bind(move || vec![SharedString::from(copy::PW_INCLUDED()); props.benefits.with(|b| b.len())])).variant(DescriptionListVariant::Rows)
                )
                .child(
                    link().text(copy::PW_SIGN_IN()).href("").variant(LinkVariant::Inline).on_press(move || cx.emit(PaywallEvent::SignIn))
                )
        })
    })
}
