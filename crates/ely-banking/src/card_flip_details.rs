//! 0514 CardFlipDetails: a card's face turned to its back by a held key: the full number, expiry and security code, copyable, hidden again with one press. (compose 4b766c6f)

use ely_nsh_base::{ButtonVariant, CardVariant, CopyButtonVariant, DescriptionListVariant, HoldButtonVariant, MonoReadoutVariant, StackVariant, button, card, copy_button, description_list, hold_button, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CardFlipDetails`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CardFlipDetailsProps {
    /// The full card number.
    #[prop(default)]
    pub number: Prop<SharedString>,
    /// The expiry, `MM/YY`.
    #[prop(default)]
    pub expiry: Prop<SharedString>,
    /// The security code.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// Outlined or ink card.
    #[prop(default)]
    pub variant: Prop<CardFlipDetailsVariant>,
}

/// The looks of [`CardFlipDetails`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CardFlipDetailsVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// An inverted card.
    Ink,
}

/// What a [`CardFlipDetails`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CardFlipDetailsEvent {
    /// The back was shown.
    Reveal,
}

/// a card's face turned to its back by a held key: the full number, expiry and security code, copyable, hidden again with one press.
#[component]
pub fn CardFlipDetails(props: CardFlipDetailsProps, cx: Scope<CardFlipDetailsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let back = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let side = dynamic(move || if back.get() {
                stack().variant(StackVariant::Column)
                    .child(description_list().title(copy::CF_BACK()).terms(split(copy::CF_TERMS())).details(vec![props.number.get(), props.expiry.get(), props.code.get()]).variant(DescriptionListVariant::Rows))
                    .child(stack().variant(StackVariant::Row)
                        .child(copy_button().value(props.number.get()).label(copy::CF_COPY()).variant(CopyButtonVariant::Outline))
                        .child(button().label(copy::CF_HIDE()).variant(ButtonVariant::Quiet).on_press(move || back.set(false))))
                    .into_element()
            } else {
                stack().variant(StackVariant::Column)
                    .child(mono_readout().label(copy::CF_FRONT()).variant(MonoReadoutVariant::Frame).places(19)
                        .value(SharedString::from(copy::CF_MASKED().replace("{last4}", &props.number.with(|n| n.get(n.len().saturating_sub(4)..).unwrap_or_default().to_owned())))))
                    .child(hold_button().label(copy::CF_HOLD()).variant(HoldButtonVariant::Confirm).on_confirm(move || { back.set(true); cx.emit(CardFlipDetailsEvent::Reveal) }))
                    .into_element()
            });
            card().title(copy::CF_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { CardFlipDetailsVariant::Outline => CardVariant::Outline, CardFlipDetailsVariant::Ink => CardVariant::Ink }))
                .child(
                    side
                )
        })
    })
}
