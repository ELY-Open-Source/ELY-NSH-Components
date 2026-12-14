//! 2151 PurchaseConfirm: confirming a purchase: the item with its picture, the price, the coin left after, a warning when there is not enough, and keys to buy or go back. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CalloutVariant, DescriptionListVariant, DialogVariant, Size, StackVariant, button, callout, description_list, dialog, stack, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PurchaseConfirm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PurchaseConfirmProps {
    /// Whether it shows.
    #[prop(default)]
    pub open: Prop<bool>,
    /// What is bought.
    #[prop(default)]
    pub item: Prop<SharedString>,
    /// Its picture.
    #[prop(default)]
    pub picture: Prop<SharedString>,
    /// Its price.
    #[prop(default)]
    pub price: Prop<f64>,
    /// The coin held.
    #[prop(default)]
    pub coin: Prop<f64>,
    /// Outline or danger dialog.
    #[prop(default)]
    pub variant: Prop<PurchaseConfirmVariant>,
}

/// The looks of [`PurchaseConfirm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PurchaseConfirmVariant {
    /// Outline.
    #[default]
    Outline,
    /// Danger.
    Destructive,
}

/// What a [`PurchaseConfirm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PurchaseConfirmEvent {
    /// The purchase was confirmed.
    Confirm,
    /// It was called off.
    Cancel,
}

/// confirming a purchase: the item with its picture, the price, the coin left after, a warning when there is not enough, and keys to buy or go back.
#[component]
pub fn PurchaseConfirm(props: PurchaseConfirmProps, cx: Scope<PurchaseConfirmEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let short = move || props.price.get() > props.coin.get();
            dialog().open(props.open).title(copy::PC_TITLE()).on_close(move || cx.emit(PurchaseConfirmEvent::Cancel))
                .variant(Prop::bind(move || match props.variant.get() { PurchaseConfirmVariant::Outline => DialogVariant::Outline, PurchaseConfirmVariant::Destructive => DialogVariant::Destructive }))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            thumbnail().src(props.picture).label(props.item).announce(copy::PC_ANNOUNCE()).size(Size::Small)
                        )
                        .child(
                            description_list().terms(Prop::bind(move || ely_nsh_base::copy::parts(copy::PC_TERMS()).into_iter().map(SharedString::from).collect::<Vec<_>>())).variant(DescriptionListVariant::Rows)
                                .details(Prop::bind(move || vec![SharedString::from(format!("{:.0}", props.price.get())), SharedString::from(format!("{:.0}", props.coin.get() - props.price.get()))]))
                        )
                )
                .child(
                    dynamic(move || short().then(|| callout().title(copy::PC_SHORT()).body(copy::PC_SHORT_BODY()).variant(CalloutVariant::Warning)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::PC_BACK()).variant(ButtonVariant::Quiet).on_press(move || cx.emit(PurchaseConfirmEvent::Cancel))
                        )
                        .child(
                            button().label(copy::PC_BUY()).variant(ButtonVariant::Primary).disabled(Prop::bind(short)).on_press(move || cx.emit(PurchaseConfirmEvent::Confirm))
                        )
                )
        })
    })
}
