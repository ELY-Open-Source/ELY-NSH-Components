//! 0747 ReplenishmentSuggest: suggested restocks, each with its supplier and a quantity that can be changed before ordering; lines set to zero drop out, the order's cost totalled and placed with one key. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, NumberFieldVariant, NumberRange, PanelVariant, Size, StackVariant, button, number_display, number_field, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReplenishmentSuggest`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReplenishmentSuggestProps {
    /// The SKUs to restock.
    #[prop(default)]
    pub skus: Prop<Vec<SharedString>>,
    /// Each one's supplier and lead time.
    #[prop(default)]
    pub suppliers: Prop<Vec<SharedString>>,
    /// The quantity suggested for each.
    #[prop(default)]
    pub quantities: Prop<Vec<f64>>,
    /// Each one's unit cost.
    #[prop(default)]
    pub costs: Prop<Vec<f64>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Stepper or spin quantities.
    #[prop(default)]
    pub variant: Prop<ReplenishmentSuggestVariant>,
}

/// The looks of [`ReplenishmentSuggest`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReplenishmentSuggestVariant {
    /// Stepper quantities.
    #[default]
    Stepper,
    /// Spin quantities.
    Spin,
}

/// What a [`ReplenishmentSuggest`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReplenishmentSuggestEvent {
    /// The order was placed, one quantity per SKU.
    #[args(quantities)]
    Order(Vec<f64>),
}

/// suggested restocks, each with its supplier and a quantity that can be changed before ordering; lines set to zero drop out, the order's cost totalled and placed with one key.
#[component]
pub fn ReplenishmentSuggest(props: ReplenishmentSuggestProps, cx: Scope<ReplenishmentSuggestEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let qty = signal(Vec::<f64>::new());
            effect(move || qty.set(props.quantities.get()));
            let at = move |i: usize| qty.with(|q| q.get(i).copied().unwrap_or_default());
            let total = move || props.costs.with(|c| c.iter().enumerate().map(|(i, x)| x * at(i)).sum::<f64>());
            let lines = dynamic(move || stack().variant(StackVariant::Column).children(props.skus.get().into_iter().enumerate().map(|(i, sku)|
                number_field().label(sku).hint(props.suppliers.with(|s| s.get(i).cloned().unwrap_or_default())).value(at(i)).range(NumberRange::new(0.0, 99999.0, 1.0))
                    .variant(match props.variant.get() { ReplenishmentSuggestVariant::Stepper => NumberFieldVariant::Stepper, ReplenishmentSuggestVariant::Spin => NumberFieldVariant::Spin })
                    .on_change(move |x: &f64| qty.update(|q| { if q.len() <= i { q.resize(i + 1, 0.0) } q[i] = *x }))
            )).into_element());
            panel().title(copy::RS_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    lines
                )
                .child(
                    number_display().label(copy::RS_TOTAL()).value(Prop::bind(total)).decimals(2).unit(props.currency).size(Size::Large)
                )
                .child(
                    button().label(copy::RS_ORDER()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || total() == 0.0)).on_press(move || cx.emit(ReplenishmentSuggestEvent::Order(qty.get())))
                )
        })
    })
}
