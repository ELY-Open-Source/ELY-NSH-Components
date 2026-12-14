//! 0382 OrderTypeSelector: order types as cards with what each does; the arrows move the choice. (compose b5d59089)

use ely_nsh_base::{RadioGroupVariant, Size, radio_group};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OrderTypeSelector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OrderTypeSelectorProps {
    /// The chosen type.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Cards, a list, or deposit methods.
    #[prop(default)]
    pub variant: Prop<OrderTypeSelectorVariant>,
    /// The rows' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`OrderTypeSelector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OrderTypeSelectorVariant {
    /// One card per type.
    #[default]
    Card,
    /// A plain list.
    List,
    /// Deposit methods as cards, with time and fee.
    /// Alias 0458 DepositMethodPicker: ways to fund the account as cards with how long each takes and what it costs.
    Deposit,
}

/// What a [`OrderTypeSelector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OrderTypeSelectorEvent {
    /// Another type was chosen.
    #[args(index)]
    Change(u32),
}

/// order types as cards with what each does; the arrows move the choice.
#[component]
pub fn OrderTypeSelector(props: OrderTypeSelectorProps, cx: Scope<OrderTypeSelectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let deposit = move || props.variant.get() == OrderTypeSelectorVariant::Deposit;
            radio_group().label(Prop::bind(move || SharedString::from(if deposit() { copy::DM_TITLE() } else { copy::OS_TITLE() }))).value(props.value).size(props.size)
                .items(Prop::bind(move || split(if deposit() { copy::DM_METHODS() } else { copy::OS_TYPES() })))
                .hints(Prop::bind(move || split(if deposit() { copy::DM_TIMES() } else { copy::OS_HINTS() })))
                .meta(Prop::bind(move || if deposit() { split(copy::DM_FEES()) } else { Vec::new() }))
                .variant(Prop::bind(move || match props.variant.get() { OrderTypeSelectorVariant::Card | OrderTypeSelectorVariant::Deposit => RadioGroupVariant::Card, OrderTypeSelectorVariant::List => RadioGroupVariant::List }))
                .on_change(move |i: &u32| cx.emit(OrderTypeSelectorEvent::Change(*i)))
        })
    })
}
