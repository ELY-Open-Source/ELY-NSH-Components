//! 0630 CartSummary: what the cart comes to: subtotal, discount, shipping and tax as rows, the total large under them, a checkout key that works while it hands off. (compose bb3b4726)

use ely_nsh_base::{DescriptionListVariant, DividerVariant, LoadingButtonVariant, PanelVariant, Size, description_list, divider, loading_button, number_display, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CartSummary`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CartSummaryProps {
    /// Subtotal, discount, shipping and tax.
    #[prop(default)]
    pub amounts: Prop<Vec<f64>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Checkout is handing off.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<CartSummaryVariant>,
}

/// The looks of [`CartSummary`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CartSummaryVariant {
    /// Amounts in rows.
    #[default]
    Rows,
    /// Amounts in cells.
    Cells,
}

/// What a [`CartSummary`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CartSummaryEvent {
    /// Checkout was asked for.
    Checkout,
}

/// what the cart comes to: subtotal, discount, shipping and tax as rows, the total large under them, a checkout key that works while it hands off.
#[component]
pub fn CartSummary(props: CartSummaryProps, cx: Scope<CartSummaryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = move |i: usize| props.amounts.with(|a| a.get(i).copied().unwrap_or_default());
            let total = move || at(0) - at(1) + at(2) + at(3);
            panel().title(copy::CS_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    description_list().title(copy::CS_BREAKDOWN()).terms(split(copy::CS_TERMS()))
                        .details(Prop::bind(move || (0..4).map(|i| SharedString::from(if i == 1 { format!("-{:.2}", at(i)) } else { format!("{:.2}", at(i)) })).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { CartSummaryVariant::Rows => DescriptionListVariant::Rows, CartSummaryVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    divider().variant(DividerVariant::Heavy)
                )
                .child(
                    number_display().label(copy::CS_TOTAL()).value(Prop::bind(total)).decimals(2).unit(props.currency).size(Size::Large)
                )
                .child(
                    loading_button().label(copy::CS_CHECKOUT()).loading(props.loading).variant(LoadingButtonVariant::Primary).size(Size::Large).on_press(move || cx.emit(CartSummaryEvent::Checkout))
                )
        })
    })
}
