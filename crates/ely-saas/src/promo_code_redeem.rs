//! 1115 PromoCodeRedeem: redeeming a promo code: the code typed and applied, why it failed if it did, and the code in force as a tag that can be removed. (compose ffc44666)

use ely_nsh_base::{AlertVariant, LoadingButtonVariant, Size, StackVariant, TagVariant, alert, input_affix, loading_button, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PromoCodeRedeem`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PromoCodeRedeemProps {
    /// The code in force; empty shows none.
    #[prop(default)]
    pub applied: Prop<SharedString>,
    /// Why the last code failed; empty shows none.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// Checking: the key spins.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Outlined, ink or railed tag.
    #[prop(default)]
    pub variant: Prop<PromoCodeRedeemVariant>,
}

/// The looks of [`PromoCodeRedeem`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PromoCodeRedeemVariant {
    /// An outlined tag.
    #[default]
    Outline,
    /// An ink tag.
    Ink,
    /// A tag with a rail.
    Rail,
}

/// What a [`PromoCodeRedeem`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PromoCodeRedeemEvent {
    /// A code was applied.
    #[args(code)]
    Apply(String),
    /// The code in force was removed.
    Remove,
}

/// redeeming a promo code: the code typed and applied, why it failed if it did, and the code in force as a tag that can be removed.
#[component]
pub fn PromoCodeRedeem(props: PromoCodeRedeemProps, cx: Scope<PromoCodeRedeemEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let code = signal(String::new());
            let tag = dynamic(move || if props.applied.get().is_empty() { stack().variant(StackVariant::Row).into_element() } else {
                tag().label(props.applied.get()).remove(copy::PO_REMOVE()).size(Size::Small)
                    .variant(match props.variant.get() { PromoCodeRedeemVariant::Outline => TagVariant::Outline, PromoCodeRedeemVariant::Ink => TagVariant::Ink, PromoCodeRedeemVariant::Rail => TagVariant::Rail })
                    .on_remove(move || cx.emit(PromoCodeRedeemEvent::Remove)).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            input_affix().label(copy::PO_CODE()).placeholder(copy::PO_HINT()).prefix("#").size(Size::Small).on_change(move |v: &String| code.set(v.to_uppercase())).on_submit(move |v: &String| cx.emit(PromoCodeRedeemEvent::Apply(v.to_uppercase())))
                        )
                        .child(
                            loading_button().label(copy::PO_APPLY()).loading(props.loading).variant(LoadingButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(PromoCodeRedeemEvent::Apply(code.get())))
                        )
                )
                .child(
                    alert().title(copy::PO_FAILED()).body(props.error).variant(AlertVariant::Danger)
                )
                .child(
                    tag
                )
        })
    })
}
