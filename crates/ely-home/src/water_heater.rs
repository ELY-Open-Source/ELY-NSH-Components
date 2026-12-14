//! 1518 WaterHeater: the water heater: the tank temperature on a gauge, the set point, and the eco, boost or holiday mode. (compose 7fde77d6)

use ely_nsh_base::{GaugeChartVariant, NumberRange, Size, SliderVariant, StackVariant, gauge_chart, segmented_control, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WaterHeater`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WaterHeaterProps {
    /// The tank temperature in °C.
    #[prop(default)]
    pub temperature: Prop<f64>,
    /// The set point in °C, 40 to 75.
    #[prop(default)]
    pub target: Prop<f64>,
    /// An arc or meter gauge.
    #[prop(default)]
    pub variant: Prop<WaterHeaterVariant>,
}

/// The looks of [`WaterHeater`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WaterHeaterVariant {
    /// An arc.
    #[default]
    Arc,
    /// A meter.
    Meter,
}

/// What a [`WaterHeater`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WaterHeaterEvent {
    /// The set point moved.
    #[args(celsius)]
    Target(f64),
    /// The mode changed: 0 eco, 1 boost, 2 holiday.
    #[args(mode)]
    Mode(u32),
}

/// the water heater: the tank temperature on a gauge, the set point, and the eco, boost or holiday mode.
#[component]
pub fn WaterHeater(props: WaterHeaterProps, cx: Scope<WaterHeaterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    gauge_chart().label(copy::WH_TANK()).value(props.temperature).max(80.0).unit(copy::WH_UNIT()).marks(split(copy::WH_MARKS()))
                        .variant(Prop::bind(move || match props.variant.get() { WaterHeaterVariant::Arc => GaugeChartVariant::Arc, WaterHeaterVariant::Meter => GaugeChartVariant::Meter }))
                )
                .child(
                    slider().label(copy::WH_TARGET()).format(copy::WH_DEGREES()).value(Prop::bind(move || vec![props.target.get()])).range(NumberRange::new(40.0, 75.0, 1.0)).variant(SliderVariant::Bar).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| cx.emit(WaterHeaterEvent::Target(v.first().copied().unwrap_or(0.0))))
                )
                .child(
                    segmented_control().label(copy::WH_MODE()).items(split(copy::WH_MODES())).value(0).size(Size::Small).on_change(move |i: &u32| cx.emit(WaterHeaterEvent::Mode(*i)))
                )
        })
    })
}
