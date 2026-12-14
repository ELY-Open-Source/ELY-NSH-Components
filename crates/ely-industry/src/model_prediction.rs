//! 2292 ModelPrediction: a model's prediction: the measured value, the forecast and its band over the coming hours, and the model's mean error. (compose 0b56c0d9)

use ely_nsh_base::{LineChartVariant, NumberDisplayVariant, Size, StackVariant, line_chart, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ModelPrediction`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ModelPredictionProps {
    /// Each hour.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// Measured so far.
    #[prop(default)]
    pub actual: Prop<Vec<f64>>,
    /// The forecast.
    #[prop(default)]
    pub forecast: Prop<Vec<f64>>,
    /// The low and high edges of the band.
    #[prop(default)]
    pub band: Prop<Vec<Vec<f64>>>,
    /// Mean error in percent.
    #[prop(default)]
    pub error: Prop<f64>,
    /// Line or area.
    #[prop(default)]
    pub variant: Prop<ModelPredictionVariant>,
}

/// The looks of [`ModelPrediction`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ModelPredictionVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// a model's prediction: the measured value, the forecast and its band over the coming hours, and the model's mean error.
#[component]
pub fn ModelPrediction(props: ModelPredictionProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    number_display().label(copy::MP_ERROR()).value(props.error).decimals(1u32).unit(copy::MP_PERCENT()).variant(NumberDisplayVariant::Delta).size(Size::Small)
                )
                .child(
                    line_chart().label(copy::MP_TITLE()).series(split(copy::MP_SERIES())).ticks(props.ticks).unit(copy::MP_UNIT())
                        .values(Prop::bind(move || { let mut v = vec![props.actual.get(), props.forecast.get()]; v.extend(props.band.get()); v }))
                        .variant(Prop::bind(move || match props.variant.get() { ModelPredictionVariant::Line => LineChartVariant::Line, ModelPredictionVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
