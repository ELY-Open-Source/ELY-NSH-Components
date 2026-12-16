//! 0513 CardDisplay: a bank card drawn flat at card proportions: the bank's mark and network, the masked number in a window, holder and expiry. (compose e926d1c2)

use ely_nsh_base::{AspectRatioVariant, BadgeVariant, LogoVariant, MonoReadoutVariant, Size, StackVariant, TextVariant, aspect_ratio, badge, logo, mono_readout, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CardDisplay`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CardDisplayProps {
    /// The bank's mark.
    #[prop(default)]
    pub bank: Prop<SharedString>,
    /// The card network.
    #[prop(default)]
    pub network: Prop<SharedString>,
    /// The number's last four digits.
    #[prop(default)]
    pub last4: Prop<SharedString>,
    /// The holder's name.
    #[prop(default)]
    pub holder: Prop<SharedString>,
    /// The expiry, `MM/YY`.
    #[prop(default)]
    pub expiry: Prop<SharedString>,
    /// A framed or plain face.
    #[prop(default)]
    pub variant: Prop<CardDisplayVariant>,
    /// The window's type size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`CardDisplay`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CardDisplayVariant {
    /// A framed face.
    #[default]
    Frame,
    /// A plain face.
    Plain,
}

/// a bank card drawn flat at card proportions: the bank's mark and network, the masked number in a window, holder and expiry.
#[component]
pub fn CardDisplay(props: CardDisplayProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            aspect_ratio().ratio(1.586).label(Prop::bind(move || SharedString::from(copy::CD_LABEL().replace("{bank}", &props.bank.get()).replace("{last4}", &props.last4.get()))))
                .variant(Prop::bind(move || match props.variant.get() { CardDisplayVariant::Frame => AspectRatioVariant::Frame, CardDisplayVariant::Plain => AspectRatioVariant::Plain }))
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            stack().variant(StackVariant::Row)
                                .child(
                                    logo().mark(props.bank).label(props.bank).variant(LogoVariant::Mark).size(Size::Small)
                                )
                                .child(
                                    badge().label(props.network).variant(BadgeVariant::Outline)
                                )
                        )
                        .child(
                            mono_readout().label(copy::CD_NUMBER()).variant(MonoReadoutVariant::Frame).places(19).size(props.size)
                                .value(Prop::bind(move || SharedString::from(copy::CD_MASKED().replace("{last4}", &props.last4.get()))))
                        )
                        .child(
                            stack().variant(StackVariant::Row)
                                .child(
                                    text().text(props.holder).variant(TextVariant::Body)
                                )
                                .child(
                                    text().text(props.expiry).variant(TextVariant::Muted)
                                )
                        )
                )
        })
    })
}
