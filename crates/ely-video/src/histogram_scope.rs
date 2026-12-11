//! 1412 HistogramScope: the histogram: the red, green and blue counts across the levels, with how much is clipped in the shadows and highlights. (compose 32bef21a)

use ely_base::{LineChartVariant, StackVariant, StatusBarVariant, line_chart, stack, status_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HistogramScope`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HistogramScopeProps {
    /// The red, green and blue counts, one per level band.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The level band names along the bottom.
    #[prop(default)]
    pub bands: Prop<Vec<SharedString>>,
    /// The shadows and highlights clipped, as shown.
    #[prop(default)]
    pub clipped: Prop<Vec<SharedString>>,
    /// Filled or line traces.
    #[prop(default)]
    pub variant: Prop<HistogramScopeVariant>,
}

/// The looks of [`HistogramScope`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HistogramScopeVariant {
    /// Filled traces.
    #[default]
    Area,
    /// Line traces.
    Line,
}

/// the histogram: the red, green and blue counts across the levels, with how much is clipped in the shadows and highlights.
#[component]
pub fn HistogramScope(props: HistogramScopeProps) -> impl IntoElement {
    stack().variant(StackVariant::Column)
        .child(
            line_chart().label(copy::HS_CHART).series(Prop::bind(move || copy::HS_CHANNELS.split(" | ").map(SharedString::from).collect::<Vec<_>>())).values(props.values).ticks(props.bands).unit(copy::HS_UNIT)
                .variant(Prop::bind(move || match props.variant.get() { HistogramScopeVariant::Area => LineChartVariant::Area, HistogramScopeVariant::Line => LineChartVariant::Line }))
        )
        .child(
            status_bar().label(copy::HS_CLIP).items(Prop::bind(move || copy::HS_ENDS.split(" | ").map(SharedString::from).collect::<Vec<_>>())).values(props.clipped).variant(StatusBarVariant::Ink)
        )
}
