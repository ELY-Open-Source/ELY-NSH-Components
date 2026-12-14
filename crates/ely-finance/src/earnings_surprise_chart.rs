//! 0421 EarningsSurpriseChart: reported against expected EPS per quarter as paired dots, beats and misses counted on a strip. (compose b5d59089)

use ely_nsh_base::{PanelVariant, ScatterChartVariant, kpi_strip, panel, scatter_chart};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EarningsSurpriseChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EarningsSurpriseChartProps {
    /// Quarter labels, oldest first.
    #[prop(default)]
    pub quarters: Prop<Vec<SharedString>>,
    /// Consensus EPS per quarter.
    #[prop(default)]
    pub estimates: Prop<Vec<f64>>,
    /// Reported EPS per quarter.
    #[prop(default)]
    pub actuals: Prop<Vec<f64>>,
    /// Dots or bubbles.
    #[prop(default)]
    pub variant: Prop<EarningsSurpriseChartVariant>,
}

/// The looks of [`EarningsSurpriseChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EarningsSurpriseChartVariant {
    /// Dots.
    #[default]
    Scatter,
    /// Bubbles sized by surprise.
    Bubble,
}

/// reported against expected EPS per quarter as paired dots, beats and misses counted on a strip.
#[component]
pub fn EarningsSurpriseChart(props: EarningsSurpriseChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let points = move || { let e = props.estimates.get(); let a = props.actuals.get();
                e.iter().enumerate().map(|(i, v)| vec![0.0, i as f64, *v, 1.0]).chain(a.iter().enumerate().map(|(i, v)| vec![1.0, i as f64, *v, 1.0 + (v - e.get(i).copied().unwrap_or(*v)).abs() * 10.0])).collect::<Vec<_>>() };
            let beats = move || props.actuals.with(|a| a.iter().zip(props.estimates.get()).filter(|(x, e)| **x >= *e).count());
            panel().title(copy::ES_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    scatter_chart().label(copy::ES_TITLE()).series(split(copy::ES_SERIES())).points(Prop::bind(points)).units(split(copy::ES_UNITS()))
                        .variant(Prop::bind(move || match props.variant.get() { EarningsSurpriseChartVariant::Scatter => ScatterChartVariant::Scatter, EarningsSurpriseChartVariant::Bubble => ScatterChartVariant::Bubble }))
                )
                .child(
                    kpi_strip().label(copy::ES_RECORD()).items(split(copy::ES_RECORD_NAMES()))
                        .values(Prop::bind(move || { let n = props.actuals.with(Vec::len); vec![beats().to_string().into(), (n - beats()).to_string().into()] }))
                )
        })
    })
}
