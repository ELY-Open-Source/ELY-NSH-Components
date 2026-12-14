//! 1703 RangeEstimator: what if: drag the speed and the air temperature, switch the climate, and see the range they leave. (compose eaaaed5c)

use ely_nsh_base::{NumberDisplayVariant, NumberRange, Size, StackVariant, number_display, slider, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

const CRUISE: f64 = 90.0;
const PER_KMH: f64 = 0.006;
const MILD: f64 = 20.0;
const PER_DEGREE: f64 = 0.008;
const CLIMATE: f64 = 0.94;

/// The props of [`RangeEstimator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RangeEstimatorProps {
    /// The rated range.
    #[prop(default)]
    pub rated: Prop<f64>,
    /// A plain or signed readout.
    #[prop(default)]
    pub variant: Prop<RangeEstimatorVariant>,
}

/// The looks of [`RangeEstimator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RangeEstimatorVariant {
    /// Plain.
    #[default]
    Plain,
    /// Signed by the change.
    Delta,
}

/// what if: drag the speed and the air temperature, switch the climate, and see the range they leave.
#[component]
pub fn RangeEstimator(props: RangeEstimatorProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let speed = signal(100.0_f64);
            let air = signal(20.0_f64);
            let climate = signal(true);
            let range = move || props.rated.get() * (1.0 - (speed.get() - CRUISE).max(0.0) * PER_KMH) * (1.0 - (MILD - air.get()).abs() * PER_DEGREE) * if climate.get() { CLIMATE } else { 1.0 };
            stack().variant(StackVariant::Column)
                .child(
                    number_display().label(copy::RG_RANGE()).value(Prop::bind(range)).unit(copy::RG_UNIT()).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { RangeEstimatorVariant::Plain => NumberDisplayVariant::Plain, RangeEstimatorVariant::Delta => NumberDisplayVariant::Delta }))
                )
                .child(
                    slider().label(copy::RG_SPEED()).format(copy::RG_SPEED_READ()).value(Prop::bind(move || vec![speed.get()])).range(NumberRange::new(50.0, 130.0, 10.0)).size(Size::Small).on_change(move |v: &Vec<f64>| speed.set(v.first().copied().unwrap_or(0.0)))
                )
                .child(
                    slider().label(copy::RG_AIR()).format(copy::RG_AIR_READ()).value(Prop::bind(move || vec![air.get()])).range(NumberRange::new(-10.0, 35.0, 5.0)).size(Size::Small).on_change(move |v: &Vec<f64>| air.set(v.first().copied().unwrap_or(0.0)))
                )
                .child(
                    switch().label(copy::RG_CLIMATE()).on(copy::RG_ON()).off(copy::RG_OFF()).checked(Prop::bind(move || climate.get())).on_change(move |v: &bool| climate.set(*v))
                )
        })
    })
}
