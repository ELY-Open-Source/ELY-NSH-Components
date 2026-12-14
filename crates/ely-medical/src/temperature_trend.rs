//! 0919 TemperatureTrend: body temperature: the latest on a dial in Celsius or Fahrenheit, a fever lamp lit from 38 °C, and recent readings as a trace. (compose 3d84b62d)

use ely_nsh_base::{AnalogGaugeVariant, LedIndicatorVariant, Size, SparklineVariant, StackVariant, analog_gauge, led_indicator, segmented_control, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TemperatureTrend`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TemperatureTrendProps {
    /// Readings in Celsius, oldest first.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// Panel or ink dial.
    #[prop(default)]
    pub variant: Prop<TemperatureTrendVariant>,
    /// The dial's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`TemperatureTrend`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TemperatureTrendVariant {
    /// A panel dial.
    #[default]
    Panel,
    /// An ink dial.
    Ink,
}

/// body temperature: the latest on a dial in Celsius or Fahrenheit, a fever lamp lit from 38 °C, and recent readings as a trace.
#[component]
pub fn TemperatureTrend(props: TemperatureTrendProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let unit = signal(0u32);
            let conv = move |c: f64| if unit.get() == 1 { c * 9.0 / 5.0 + 32.0 } else { c };
            let last = move || props.values.with(|v| v.last().copied().unwrap_or(0.0));
            let word = move || split(copy::TM_UNITS())[unit.get().min(1) as usize].clone();
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::TM_UNIT()).items(split(copy::TM_UNITS())).value(Prop::bind(move || unit.get())).on_change(move |i: &u32| unit.set(*i)).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            analog_gauge().label(copy::TM_LATEST()).value(Prop::bind(move || conv(last()) as f32)).min(Prop::bind(move || conv(35.0) as f32)).max(Prop::bind(move || conv(42.0) as f32)).size(props.size)
                                .labels(Prop::bind(move || { let mut l = split(copy::TM_ENDS()); l.insert(0, word()); l }))
                                .variant(Prop::bind(move || match props.variant.get() { TemperatureTrendVariant::Panel => AnalogGaugeVariant::Panel, TemperatureTrendVariant::Ink => AnalogGaugeVariant::Ink }))
                        )
                        .child(
                            led_indicator().label(copy::TM_FEVER()).lit(Prop::bind(move || last() >= 38.0)).on(copy::TM_FEVER_ON()).off(copy::TM_FEVER_OFF()).variant(LedIndicatorVariant::Accent)
                        )
                )
                .child(
                    sparkline().label(copy::TM_RECENT()).values(Prop::bind(move || props.values.with(|v| v.iter().map(|x| conv(*x)).collect::<Vec<_>>()))).unit(Prop::bind(word)).variant(SparklineVariant::Line).size(Size::Large)
                )
        })
    })
}
