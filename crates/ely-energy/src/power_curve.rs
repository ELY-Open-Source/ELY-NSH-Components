//! 2327 PowerCurve: the power curve: the warranted curve and measured ten-minute points by wind speed, and how far the measured energy runs from the curve. (compose df1b3680)

use ely_nsh_base::{KpiStripVariant, ScatterChartVariant, StackVariant, kpi_strip, scatter_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PowerCurve`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PowerCurveProps {
    /// The wind speeds on the warranted curve.
    #[prop(default)]
    pub speeds: Prop<Vec<f64>>,
    /// The warranted output at each speed.
    #[prop(default)]
    pub warranted: Prop<Vec<f64>>,
    /// Each measured point: wind speed and output.
    #[prop(default)]
    pub measured: Prop<Vec<Vec<f64>>>,
    /// Measured energy against the curve.
    #[prop(default)]
    pub deviation: Prop<SharedString>,
    /// Dots or bubbles.
    #[prop(default)]
    pub variant: Prop<PowerCurveVariant>,
}

/// The looks of [`PowerCurve`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PowerCurveVariant {
    /// Dots.
    #[default]
    Scatter,
    /// Bubbles.
    Bubble,
}

/// the power curve: the warranted curve and measured ten-minute points by wind speed, and how far the measured energy runs from the curve.
#[component]
pub fn PowerCurve(props: PowerCurveProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let points = move || { let mut p = props.speeds.with(|s| s.iter().zip(props.warranted.get()).map(|(x, y)| vec![0.0, *x, y, 1.0]).collect::<Vec<_>>());
              p.extend(props.measured.with(|m| m.iter().map(|v| vec![1.0, v.first().copied().unwrap_or(0.0), v.get(1).copied().unwrap_or(0.0), 1.0]).collect::<Vec<_>>())); p };
            stack().variant(StackVariant::Column)
                .child(
                    scatter_chart().label(copy::PC_TITLE()).series(split(copy::PC_SERIES())).points(Prop::bind(points)).units(split(copy::PC_UNITS()))
                        .variant(Prop::bind(move || match props.variant.get() { PowerCurveVariant::Scatter => ScatterChartVariant::Scatter, PowerCurveVariant::Bubble => ScatterChartVariant::Bubble }))
                )
                .child(
                    kpi_strip().label(copy::PC_SUMMARY()).items(split(copy::PC_ITEMS())).values(Prop::bind(move || vec![props.deviation.get()])).variant(KpiStripVariant::Strip)
                )
        })
    })
}
