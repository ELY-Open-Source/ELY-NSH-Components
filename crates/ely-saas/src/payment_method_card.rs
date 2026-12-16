//! 1108 PaymentMethodCard: the card on file: its brand, last four digits and expiry tagged default, a key to replace it with a new card form, and a key to remove it. (compose ffc44666)

use ely_nsh_base::{BadgeVariant, ButtonVariant, MonoReadoutVariant, PaymentCardFormEvent, PaymentCardFormVariant, SilkscreenLabelVariant, Size, StackVariant, TextVariant, badge, button, mono_readout, payment_card_form, silkscreen_label, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PaymentMethodCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PaymentMethodCardProps {
    /// The card's brand.
    #[prop(default)]
    pub brand: Prop<SharedString>,
    /// Its last four digits.
    #[prop(default)]
    pub last4: Prop<SharedString>,
    /// Its expiry, MM/YY.
    #[prop(default)]
    pub expiry: Prop<SharedString>,
    /// A card or plain fields when replacing.
    #[prop(default)]
    pub variant: Prop<PaymentMethodCardVariant>,
}

/// The looks of [`PaymentMethodCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PaymentMethodCardVariant {
    /// A card.
    #[default]
    Card,
    /// Plain fields.
    Fields,
}

/// What a [`PaymentMethodCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaymentMethodCardEvent {
    /// A new card was entered.
    #[args(number, expiry, code, holder)]
    Replace(String, String, String, String),
    /// Removing the card was asked for.
    Remove,
}

/// the card on file: its brand, last four digits and expiry tagged default, a key to replace it with a new card form, and a key to remove it.
#[component]
pub fn PaymentMethodCard(props: PaymentMethodCardProps, cx: Scope<PaymentMethodCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let editing = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let form = dynamic(move || if editing.get() {
                payment_card_form().title(copy::PY_NEW()).labels(split(copy::PY_FIELDS())).errors(split(copy::PY_ERRORS())).submit(copy::PY_SAVE())
                    .variant(match props.variant.get() { PaymentMethodCardVariant::Card => PaymentCardFormVariant::Card, PaymentMethodCardVariant::Fields => PaymentCardFormVariant::Fields })
                    .on_submit(move |e: &PaymentCardFormEvent| { let PaymentCardFormEvent::Submit(n, x, c, h) = e; editing.set(false); cx.emit(PaymentMethodCardEvent::Replace(n.clone(), x.clone(), c.clone(), h.clone())) }).into_element()
            } else { stack().variant(StackVariant::Column).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            silkscreen_label().text(props.brand).variant(SilkscreenLabelVariant::Boxed)
                        )
                        .child(
                            mono_readout().label(copy::PY_NUMBER()).value(Prop::bind(move || SharedString::from(format!("•••• {}", props.last4.get())))).variant(MonoReadoutVariant::Frame).size(Size::Small)
                        )
                        .child(
                            badge().label(copy::PY_DEFAULT()).variant(BadgeVariant::Outline).size(Size::Small)
                        )
                )
                .child(
                    text().text(Prop::bind(move || SharedString::from(copy::PY_EXPIRES().replace("{date}", &props.expiry.get())))).variant(TextVariant::Muted)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::PY_REPLACE()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || editing.set(!editing.get()))
                        )
                        .child(
                            button().label(copy::PY_REMOVE()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(PaymentMethodCardEvent::Remove))
                        )
                )
                .child(
                    form
                )
        })
    })
}
