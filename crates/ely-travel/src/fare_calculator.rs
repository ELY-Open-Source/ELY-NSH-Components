//! 1755 FareCalculator: what a trip costs: drums for the start and end zones, who is riding, and the fare worked out on a readout. (compose f117ead0)

use ely_nsh_base::{NumberDisplayVariant, PickerWheelEvent, PickerWheelVariant, SegmentedControlVariant, Size, StackVariant, number_display, picker_wheel, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

const DISCOUNT: [f64; 3] = [1.0, 0.5, 0.7];

/// The props of [`FareCalculator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FareCalculatorProps {
    /// The zones, in order.
    #[prop(default)]
    pub zones: Prop<Vec<SharedString>>,
    /// The start zone.
    #[prop(default)]
    pub from: Prop<u32>,
    /// The end zone.
    #[prop(default)]
    pub to: Prop<u32>,
    /// The fare within one zone.
    #[prop(default)]
    pub base: Prop<f64>,
    /// The fare for each zone crossed.
    #[prop(default)]
    pub per_zone: Prop<f64>,
    /// Drum or flat wheels.
    #[prop(default)]
    pub variant: Prop<FareCalculatorVariant>,
}

/// The looks of [`FareCalculator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FareCalculatorVariant {
    /// Drum wheels.
    #[default]
    Drum,
    /// Flat wheels.
    Flat,
}

/// What a [`FareCalculator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FareCalculatorEvent {
    /// The fare changed.
    #[args(fare)]
    Change(f64),
}

/// what a trip costs: drums for the start and end zones, who is riding, and the fare worked out on a readout.
#[component]
pub fn FareCalculator(props: FareCalculatorProps, cx: Scope<FareCalculatorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let ends = signal((props.from.get_untracked(), props.to.get_untracked()));
            let rider = signal(0u32);
            let fare = move || { let (a, b) = ends.get(); ((props.base.get() + props.per_zone.get() * a.abs_diff(b) as f64) * DISCOUNT[(rider.get() as usize).min(2)] * 100.0).round() / 100.0 };
            stack().variant(StackVariant::Column)
                .child(
                    picker_wheel().label(copy::FC_ZONES()).names(split(copy::FC_ENDS())).columns(Prop::bind(move || vec![props.zones.get(), props.zones.get()])).values(Prop::bind(move || { let (a, b) = ends.get(); vec![a, b] }))
                        .variant(Prop::bind(move || match props.variant.get() { FareCalculatorVariant::Drum => PickerWheelVariant::Drum, FareCalculatorVariant::Flat => PickerWheelVariant::Flat }))
                        .on_change(move |e: &PickerWheelEvent| { let PickerWheelEvent::Change(c, i) = e; ends.update(|v| if *c == 0 { v.0 = *i } else { v.1 = *i }); cx.emit(FareCalculatorEvent::Change(fare())) })
                )
                .child(
                    segmented_control().label(copy::FC_RIDER()).items(split(copy::FC_RIDERS())).value(Prop::bind(move || rider.get())).variant(SegmentedControlVariant::Outline)
                        .on_change(move |i: &u32| { rider.set(*i); cx.emit(FareCalculatorEvent::Change(fare())) })
                )
                .child(
                    number_display().label(copy::FC_FARE()).value(Prop::bind(fare)).decimals(2u32).unit(copy::FC_CURRENCY()).variant(NumberDisplayVariant::Plain).size(Size::Large)
                )
        })
    })
}
