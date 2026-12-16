//! 2259 YieldChart: first-pass yield over time: the latest yield as a figure, the yield against the target as a chart, and how many periods fell short. (compose 247baaca)

use ely_nsh_base::{CaptionVariant, LineChartVariant, NumberDisplayVariant, StackVariant, caption, line_chart, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`YieldChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct YieldChartProps {
    /// Each period.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// Each period's yield, percent.
    #[prop(default)]
    pub yields: Prop<Vec<f64>>,
    /// The target, percent.
    #[prop(default)]
    pub target: Prop<f64>,
    /// A line or an area.
    #[prop(default)]
    pub variant: Prop<YieldChartVariant>,
}

/// The looks of [`YieldChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum YieldChartVariant {
    /// A line.
    #[default]
    Line,
    /// An area.
    Area,
}

/// first-pass yield over time: the latest yield as a figure, the yield against the target as a chart, and how many periods fell short.
#[component]
pub fn YieldChart(props: YieldChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    number_display().label(copy::YC_LATEST()).value(Prop::bind(move || props.yields.with(|y| y.last().copied().unwrap_or(0.0)))).decimals(1u32).unit(copy::YC_PERCENT()).variant(NumberDisplayVariant::Delta)
                )
                .child(
                    line_chart().label(copy::YC_TITLE()).series(split(copy::YC_SERIES())).ticks(props.ticks).unit(copy::YC_PERCENT())
                        .values(Prop::bind(move || vec![props.yields.get(), vec![props.target.get(); props.yields.with(|y| y.len())]]))
                        .variant(Prop::bind(move || match props.variant.get() { YieldChartVariant::Line => LineChartVariant::Line, YieldChartVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::YC_SHORT().replace("{n}", &props.yields.with(|y| y.iter().filter(|v| **v < props.target.get()).count()).to_string()))))
                )
        })
    })
}
