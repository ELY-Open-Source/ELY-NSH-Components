//! 0435 SentimentGauge: market sentiment from extreme fear to extreme greed on a swinging needle, its reading named and its last month drawn beside. (compose b5d59089)

use ely_nsh_base::{AnalogGaugeVariant, HeadingVariant, Size, StackVariant, analog_gauge, heading, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SentimentGauge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SentimentGaugeProps {
    /// The reading, 0 to 100.
    #[prop(default)]
    pub value: Prop<f32>,
    /// Daily readings over the last month.
    #[prop(default)]
    pub history: Prop<Vec<f64>>,
    /// Panel or ink gauge.
    #[prop(default)]
    pub variant: Prop<SentimentGaugeVariant>,
    /// The gauge's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`SentimentGauge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SentimentGaugeVariant {
    /// A panel gauge.
    #[default]
    Panel,
    /// An inverted gauge.
    Ink,
}

/// market sentiment from extreme fear to extreme greed on a swinging needle, its reading named and its last month drawn beside.
#[component]
pub fn SentimentGauge(props: SentimentGaugeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let zone = move || ely_nsh_base::copy::parts(copy::SG_ZONES()).into_iter().nth(((props.value.get() / 20.0).floor() as usize).min(4)).unwrap_or_default().to_owned();
            stack().variant(StackVariant::Row).size(props.size)
                .child(
                    analog_gauge().label(copy::SG_TITLE()).value(props.value).min(0.0).max(100.0).labels(ely_nsh_base::copy::parts(copy::SG_SCALE()).into_iter().map(SharedString::from).collect::<Vec<_>>()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { SentimentGaugeVariant::Panel => AnalogGaugeVariant::Panel, SentimentGaugeVariant::Ink => AnalogGaugeVariant::Ink }))
                )
                .child(
                    stack().variant(StackVariant::Column).size(props.size)
                        .child(
                            heading().text(Prop::bind(move || SharedString::from(zone()))).variant(HeadingVariant::Title)
                        )
                        .child(
                            sparkline().label(copy::SG_HISTORY()).values(props.history).size(props.size)
                        )
                )
        })
    })
}
