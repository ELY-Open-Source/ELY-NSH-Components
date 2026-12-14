//! 0693 ShippingLabelPrint: making a shipping label: the carrier service picked, the parcel's weight in a unit that cycles, the label drawn with its tracking bars, printed with a working key. (compose bb3b4726)

use ely_nsh_base::{BarcodeVariant, CardVariant, LoadingButtonVariant, NumberFieldVariant, NumberRange, StackVariant, barcode, card, loading_button, number_field, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShippingLabelPrint`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShippingLabelPrintProps {
    /// The carrier services.
    #[prop(default)]
    pub services: Prop<Vec<SharedString>>,
    /// The address lines.
    #[prop(default)]
    pub address: Prop<Vec<SharedString>>,
    /// The tracking number.
    #[prop(default)]
    pub tracking: Prop<SharedString>,
    /// The label is being bought.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Ink or plate bars.
    #[prop(default)]
    pub variant: Prop<ShippingLabelPrintVariant>,
}

/// The looks of [`ShippingLabelPrint`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShippingLabelPrintVariant {
    /// Ink bars.
    #[default]
    Ink,
    /// Bars on a plate.
    Plate,
}

/// What a [`ShippingLabelPrint`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShippingLabelPrintEvent {
    /// The label was bought and printed.
    #[args(service, weight)]
    Print(u32, f64),
}

/// making a shipping label: the carrier service picked, the parcel's weight in a unit that cycles, the label drawn with its tracking bars, printed with a working key.
#[component]
pub fn ShippingLabelPrint(props: ShippingLabelPrintProps, cx: Scope<ShippingLabelPrintEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let service = signal(0u32);
            let weight = signal(1.0f64);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::LB_SERVICE()).items(props.services).value(Prop::bind(move || service.get())).on_change(move |i: &u32| service.set(*i))
                )
                .child(
                    number_field().label(copy::LB_WEIGHT()).value(Prop::bind(move || weight.get())).units(split(copy::LB_UNITS())).range(NumberRange::new(0.1, 70.0, 0.1)).variant(NumberFieldVariant::Unit)
                        .on_change(move |x: &f64| weight.set(*x))
                )
                .child(
                    card().title(copy::LB_PREVIEW()).body(Prop::bind(move || SharedString::from(props.address.get().join("\n")))).variant(CardVariant::Outline)
                        .child(
                            barcode().value(props.tracking).label(copy::LB_TRACKING())
                                .variant(Prop::bind(move || match props.variant.get() { ShippingLabelPrintVariant::Ink => BarcodeVariant::Ink, ShippingLabelPrintVariant::Plate => BarcodeVariant::Plate }))
                        )
                )
                .child(
                    loading_button().label(copy::LB_PRINT()).loading(props.loading).variant(LoadingButtonVariant::Primary).on_press(move || cx.emit(ShippingLabelPrintEvent::Print(service.get(), weight.get())))
                )
        })
    })
}
