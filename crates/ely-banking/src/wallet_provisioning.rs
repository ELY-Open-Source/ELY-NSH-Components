//! 0528 WalletProvisioning: a card added to a phone or watch wallet: the device picked as cards, the issuer's terms ticked, then added with a busy key. (compose 4b766c6f)

use ely_nsh_base::{CardVariant, LoadingButtonVariant, RadioGroupVariant, card, checkbox, loading_button, radio_group};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WalletProvisioning`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WalletProvisioningProps {
    /// The card's name.
    #[prop(default)]
    pub card: Prop<SharedString>,
    /// The wallets it can go to.
    #[prop(default)]
    pub devices: Prop<Vec<SharedString>>,
    /// Outlined or rail card.
    #[prop(default)]
    pub variant: Prop<WalletProvisioningVariant>,
}

/// The looks of [`WalletProvisioning`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WalletProvisioningVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// A card with a rail.
    Rail,
}

/// What a [`WalletProvisioning`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WalletProvisioningEvent {
    /// Adding to a wallet was asked for.
    #[args(device)]
    Add(u32),
}

/// a card added to a phone or watch wallet: the device picked as cards, the issuer's terms ticked, then added with a busy key.
#[component]
pub fn WalletProvisioning(props: WalletProvisioningProps, cx: Scope<WalletProvisioningEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let device = signal(0u32);
            let agreed = signal(false);
            let busy = signal(false);
            card().title(copy::WP_TITLE()).body(props.card)
                .variant(Prop::bind(move || match props.variant.get() { WalletProvisioningVariant::Outline => CardVariant::Outline, WalletProvisioningVariant::Rail => CardVariant::Rail }))
                .child(
                    radio_group().label(copy::WP_DEVICE()).items(props.devices).value(Prop::bind(move || device.get())).variant(RadioGroupVariant::Card)
                        .on_change(move |i: &u32| device.set(*i))
                )
                .child(
                    checkbox().label(copy::WP_TERMS()).hint(copy::WP_TERMS_HINT()).checked(Prop::bind(move || agreed.get())).on_change(move |v: &bool| agreed.set(*v))
                )
                .child(
                    loading_button().label(copy::WP_ADD()).variant(LoadingButtonVariant::Primary).loading(Prop::bind(move || busy.get()))
                        .on_press(move || if agreed.get() { busy.set(true); cx.emit(WalletProvisioningEvent::Add(device.get())) })
                )
        })
    })
}
