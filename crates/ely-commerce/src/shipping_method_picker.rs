//! 0636 ShippingMethodPicker: how to ship, picked from rows with when each arrives and what it costs, and a countdown to the cut-off for next-day. (compose bb3b4726)

use ely_nsh_base::{CountdownVariant, RadioGroupVariant, Size, StackVariant, countdown, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShippingMethodPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShippingMethodPickerProps {
    /// The shipping methods.
    #[prop(default)]
    pub methods: Prop<Vec<SharedString>>,
    /// When each arrives.
    #[prop(default)]
    pub windows: Prop<Vec<SharedString>>,
    /// What each costs.
    #[prop(default)]
    pub prices: Prop<Vec<SharedString>>,
    /// The next-day cut-off, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub cutoff: Prop<f64>,
    /// The method picked.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Rows or cards.
    #[prop(default)]
    pub variant: Prop<ShippingMethodPickerVariant>,
}

/// The looks of [`ShippingMethodPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShippingMethodPickerVariant {
    /// Methods in rows.
    #[default]
    List,
    /// Methods as cards.
    Card,
}

/// What a [`ShippingMethodPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShippingMethodPickerEvent {
    /// A method was picked.
    #[args(index)]
    Change(u32),
}

/// how to ship, picked from rows with when each arrives and what it costs, and a countdown to the cut-off for next-day.
#[component]
pub fn ShippingMethodPicker(props: ShippingMethodPickerProps, cx: Scope<ShippingMethodPickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::SM_LABEL()).items(props.methods).hints(props.windows).meta(props.prices).value(props.value)
                        .variant(Prop::bind(move || match props.variant.get() { ShippingMethodPickerVariant::List => RadioGroupVariant::List, ShippingMethodPickerVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| cx.emit(ShippingMethodPickerEvent::Change(*i)))
                )
                .child(
                    countdown().label(copy::SM_CUTOFF()).target(props.cutoff).units(split(copy::SM_UNITS())).done(copy::SM_MISSED()).variant(CountdownVariant::Inline).size(Size::Small)
                )
        })
    })
}
