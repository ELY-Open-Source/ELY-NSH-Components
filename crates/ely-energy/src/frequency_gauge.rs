//! 2303 FrequencyGauge: grid frequency: a needle around the nominal frequency, the reading to three places, and a lamp while it holds its band. (compose df1b3680)

use ely_nsh_base::{AnalogGaugeVariant, LedIndicatorVariant, SegmentDisplayVariant, StackVariant, analog_gauge, led_indicator, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FrequencyGauge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FrequencyGaugeProps {
    /// The frequency.
    #[prop(default)]
    pub hz: Prop<f32>,
    /// The nominal frequency.
    #[prop(default)]
    pub nominal: Prop<f32>,
    /// A panel or ink.
    #[prop(default)]
    pub variant: Prop<FrequencyGaugeVariant>,
}

/// The looks of [`FrequencyGauge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FrequencyGaugeVariant {
    /// A panel.
    #[default]
    Panel,
    /// Ink.
    Ink,
}

/// grid frequency: a needle around the nominal frequency, the reading to three places, and a lamp while it holds its band.
#[component]
pub fn FrequencyGauge(props: FrequencyGaugeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let steady = move || (props.hz.get() - props.nominal.get()).abs() <= 0.05;
            stack().variant(StackVariant::Row)
                .child(
                    analog_gauge().label(copy::FG_TITLE()).value(props.hz).min(Prop::bind(move || props.nominal.get() - 0.5)).max(Prop::bind(move || props.nominal.get() + 0.5)).labels(split(copy::FG_LABELS()))
                        .variant(Prop::bind(move || match props.variant.get() { FrequencyGaugeVariant::Panel => AnalogGaugeVariant::Panel, FrequencyGaugeVariant::Ink => AnalogGaugeVariant::Ink }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            segment_display().label(copy::FG_READOUT()).value(Prop::bind(move || SharedString::from(format!("{:.3}", props.hz.get())))).unit(copy::FG_HZ()).places(6).variant(SegmentDisplayVariant::Led)
                        )
                        .child(
                            led_indicator().label(copy::FG_BAND()).lit(Prop::bind(steady)).on(copy::FG_IN()).off(copy::FG_OUT()).variant(LedIndicatorVariant::Signal)
                        )
                )
        })
    })
}
