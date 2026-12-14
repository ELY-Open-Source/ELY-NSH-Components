//! 1672 ClimateControl: the cabin climate: the driver's and passenger's temperature to step, the fan speed on a click knob, and where the air goes. (compose eaaaed5c)

use ely_nsh_base::{NumberFieldVariant, NumberRange, Size, StackVariant, SteppedKnobVariant, number_field, segmented_control, stack, stepped_knob};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ClimateControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ClimateControlProps {
    /// The driver's and passenger's temperature in °C.
    #[prop(default)]
    pub temps: Prop<Vec<f64>>,
    /// The fan speed position.
    #[prop(default)]
    pub fan: Prop<u32>,
    /// Where the air goes.
    #[prop(default)]
    pub airflow: Prop<u32>,
    /// Outline or inverse knob.
    #[prop(default)]
    pub variant: Prop<ClimateControlVariant>,
}

/// The looks of [`ClimateControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ClimateControlVariant {
    /// An outline knob.
    #[default]
    Outline,
    /// An inverse knob.
    Inverse,
}

/// What a [`ClimateControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClimateControlEvent {
    /// A temperature was stepped.
    #[args(side, celsius)]
    Temp(u32, f64),
    /// The fan was turned.
    #[args(speed)]
    Fan(u32),
    /// Where the air goes changed.
    #[args(vents)]
    Airflow(u32),
}

/// the cabin climate: the driver's and passenger's temperature to step, the fan speed on a click knob, and where the air goes.
#[component]
pub fn ClimateControl(props: ClimateControlProps, cx: Scope<ClimateControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let names = ely_nsh_base::copy::parts(copy::CC_SIDES()).into_iter().collect::<Vec<_>>();
            let side = move |i: u32| number_field().label(names[i as usize].clone()).value(Prop::bind(move || props.temps.with(|t| t.get(i as usize).copied().unwrap_or(21.0)))).range(NumberRange::new(16.0, 28.0, 0.5)).units(split(copy::CC_UNIT())).variant(NumberFieldVariant::Stepper)
              .on_change(move |v: &f64| cx.emit(ClimateControlEvent::Temp(i, *v)));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            side(0)
                        )
                        .child(
                            stepped_knob().label(copy::CC_FAN()).positions(split(copy::CC_SPEEDS())).value(props.fan)
                                .variant(Prop::bind(move || match props.variant.get() { ClimateControlVariant::Outline => SteppedKnobVariant::Outline, ClimateControlVariant::Inverse => SteppedKnobVariant::Inverse }))
                                .on_change(move |i: &u32| cx.emit(ClimateControlEvent::Fan(*i)))
                        )
                        .child(
                            side(1)
                        )
                )
                .child(
                    segmented_control().label(copy::CC_AIR()).items(split(copy::CC_VENTS())).value(props.airflow).size(Size::Small).on_change(move |i: &u32| cx.emit(ClimateControlEvent::Airflow(*i)))
                )
        })
    })
}
