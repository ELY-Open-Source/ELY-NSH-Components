//! 2423 FeePayment: paying a fee: the items and amounts in a ledger, the total, how to pay, and the card form or the payment note with a pay key. (compose 5fb7f096)

use ely_nsh_base::{ButtonVariant, DataTableVariant, NumberDisplayVariant, PanelVariant, PaymentCardFormEvent, PaymentCardFormVariant, Size, StackVariant, TextVariant, button, data_table, number_display, panel, payment_card_form, segmented_control, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FeePayment`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FeePaymentProps {
    /// The bill reference.
    #[prop(default)]
    pub reference: Prop<SharedString>,
    /// Each item: name and amount.
    #[prop(default)]
    pub items: Prop<Vec<Vec<SharedString>>>,
    /// The amount due.
    #[prop(default)]
    pub total: Prop<f64>,
    /// A card or plain fields.
    #[prop(default)]
    pub variant: Prop<FeePaymentVariant>,
}

/// The looks of [`FeePayment`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FeePaymentVariant {
    /// A card.
    #[default]
    Card,
    /// Plain fields.
    Fields,
}

/// What a [`FeePayment`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FeePaymentEvent {
    /// Payment was sent.
    #[args(method)]
    Pay(u32),
}

/// paying a fee: the items and amounts in a ledger, the total, how to pay, and the card form or the payment note with a pay key.
#[component]
pub fn FeePayment(props: FeePaymentProps, cx: Scope<FeePaymentEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let nth = |s: SharedString, i: u32| ely_nsh_base::copy::part(s, i as usize);
            let method = signal(0u32);
            let pay = dynamic(move || match method.get() {
                0 => payment_card_form().title(copy::FP_CARD()).labels(split(copy::FP_CARD_LABELS())).errors(split(copy::FP_CARD_ERRORS())).submit(copy::FP_PAY())
                    .variant(match props.variant.get() { FeePaymentVariant::Card => PaymentCardFormVariant::Card, FeePaymentVariant::Fields => PaymentCardFormVariant::Fields })
                    .on_submit(move |_: &PaymentCardFormEvent| cx.emit(FeePaymentEvent::Pay(0))).into_element(),
                m => stack().variant(StackVariant::Column)
                    .child(text().text(nth(copy::FP_NOTES(), m - 1)).variant(TextVariant::Muted))
                    .child(button().label(copy::FP_PAY()).variant(ButtonVariant::Primary).on_press(move || cx.emit(FeePaymentEvent::Pay(m))))
                    .into_element(),
            });
            panel().title(copy::FP_TITLE()).meta(props.reference).variant(PanelVariant::Ruled)
                .child(
                    data_table().label(copy::FP_ITEMS()).columns(split(copy::FP_COLUMNS())).rows(props.items).empty(copy::FP_EMPTY()).sort(copy::FP_SORT()).variant(DataTableVariant::Ledger).size(Size::Small)
                )
                .child(
                    number_display().value(props.total).decimals(2).label(copy::FP_TOTAL()).unit(copy::FP_UNIT()).variant(NumberDisplayVariant::Plain).size(Size::Large)
                )
                .child(
                    segmented_control().label(copy::FP_METHOD()).items(split(copy::FP_METHODS())).value(Prop::bind(move || method.get())).on_change(move |i: &u32| method.set(*i))
                )
                .child(
                    pay
                )
        })
    })
}
