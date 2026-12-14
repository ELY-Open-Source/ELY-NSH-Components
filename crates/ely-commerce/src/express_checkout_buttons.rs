//! 0639 ExpressCheckoutButtons: one-tap wallets lined up as a key group above a rule that offers the card form instead. (compose bb3b4726)

use ely_nsh_base::{ButtonGroupVariant, DividerVariant, Size, StackVariant, TextVariant, button_group, divider, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ExpressCheckoutButtons`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ExpressCheckoutButtonsProps {
    /// The wallets on offer.
    #[prop(default)]
    pub wallets: Prop<Vec<SharedString>>,
    /// Outlined or solid keys.
    #[prop(default)]
    pub variant: Prop<ExpressCheckoutButtonsVariant>,
    /// The keys' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`ExpressCheckoutButtons`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ExpressCheckoutButtonsVariant {
    /// Outlined keys.
    #[default]
    Outline,
    /// Solid keys.
    Primary,
}

/// What a [`ExpressCheckoutButtons`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ExpressCheckoutButtonsEvent {
    /// A wallet was picked to pay with.
    #[args(wallet)]
    Pay(u32),
}

/// one-tap wallets lined up as a key group above a rule that offers the card form instead.
#[component]
pub fn ExpressCheckoutButtons(props: ExpressCheckoutButtonsProps, cx: Scope<ExpressCheckoutButtonsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    text().text(copy::EX_TITLE()).variant(TextVariant::Muted)
                )
                .child(
                    button_group().label(copy::EX_TITLE()).items(props.wallets).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { ExpressCheckoutButtonsVariant::Outline => ButtonGroupVariant::Outline, ExpressCheckoutButtonsVariant::Primary => ButtonGroupVariant::Primary }))
                        .on_press(move |i: &u32| cx.emit(ExpressCheckoutButtonsEvent::Pay(*i)))
                )
                .child(
                    divider().label(copy::EX_OR()).variant(DividerVariant::Rule)
                )
        })
    })
}
