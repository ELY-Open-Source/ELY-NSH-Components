//! 0498 TransferReceipt: the receipt once money has left: a stamped card with the amount, the reference as a barcode, its terms, shared or closed. (compose e926d1c2)

use ely_nsh_base::{BarcodeVariant, ButtonVariant, CardVariant, DescriptionListVariant, barcode, button, card, description_list};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TransferReceipt`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TransferReceiptProps {
    /// The amount with its currency, as the caller writes it.
    #[prop(default)]
    pub amount: Prop<SharedString>,
    /// The transfer's reference.
    #[prop(default)]
    pub reference: Prop<SharedString>,
    /// To, from, sent at and arrival, as the caller writes them.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Outlined or ink card.
    #[prop(default)]
    pub variant: Prop<TransferReceiptVariant>,
}

/// The looks of [`TransferReceipt`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TransferReceiptVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// An inverted card.
    Ink,
}

/// What a [`TransferReceipt`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransferReceiptEvent {
    /// Sharing was asked for.
    Share,
    /// The receipt was closed.
    Done,
}

/// the receipt once money has left: a stamped card with the amount, the reference as a barcode, its terms, shared or closed.
#[component]
pub fn TransferReceipt(props: TransferReceiptProps, cx: Scope<TransferReceiptEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(copy::RC_TITLE()).body(props.amount).meta(copy::RC_STAMP()).action(copy::RC_DONE())
                .variant(Prop::bind(move || match props.variant.get() { TransferReceiptVariant::Outline => CardVariant::Outline, TransferReceiptVariant::Ink => CardVariant::Ink }))
                .on_action(move || cx.emit(TransferReceiptEvent::Done))
                .child(
                    barcode().value(props.reference).label(copy::RC_REFERENCE()).variant(BarcodeVariant::Plate)
                )
                .child(
                    description_list().title(copy::RC_TERMS()).terms(split(copy::RC_TERM_NAMES())).details(props.terms).variant(DescriptionListVariant::Rows)
                )
                .child(
                    button().label(copy::RC_SHARE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(TransferReceiptEvent::Share))
                )
        })
    })
}
