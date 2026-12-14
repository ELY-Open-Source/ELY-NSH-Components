//! 1706 PlugAndCharge: plug and charge: a switch to let the car pay when plugged in, the contract it uses, and a key to manage it. (compose eaaaed5c)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, StackVariant, button, description_list, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PlugAndCharge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PlugAndChargeProps {
    /// Plug and charge is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The provider, contract and expiry.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<PlugAndChargeVariant>,
}

/// The looks of [`PlugAndCharge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PlugAndChargeVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`PlugAndCharge`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PlugAndChargeEvent {
    /// Plug and charge was switched.
    #[args(on)]
    Change(bool),
    /// Manage was pressed.
    Manage,
}

/// plug and charge: a switch to let the car pay when plugged in, the contract it uses, and a key to manage it.
#[component]
pub fn PlugAndCharge(props: PlugAndChargeProps, cx: Scope<PlugAndChargeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    switch().label(copy::PL_LABEL()).hint(copy::PL_HINT()).on(copy::PL_ON()).off(copy::PL_OFF()).checked(props.checked).on_change(move |v: &bool| cx.emit(PlugAndChargeEvent::Change(*v)))
                )
                .child(
                    description_list().title(copy::PL_CONTRACT()).terms(split(copy::PL_TERMS())).details(props.details)
                        .variant(Prop::bind(move || match props.variant.get() { PlugAndChargeVariant::Rows => DescriptionListVariant::Rows, PlugAndChargeVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    button().label(copy::PL_MANAGE()).variant(ButtonVariant::Link).on_press(move || cx.emit(PlugAndChargeEvent::Manage))
                )
        })
    })
}
