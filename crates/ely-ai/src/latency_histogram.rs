//! 2594 LatencyHistogram: how long requests take: the median, p95 and p99, and every request's time as a histogram. (compose 20975926)

use ely_nsh_base::{BarChartVariant, KpiStripVariant, StackVariant, bar_chart, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LatencyHistogram`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LatencyHistogramProps {
    /// Each request's time in milliseconds.
    #[prop(default)]
    pub samples: Prop<Vec<f64>>,
    /// A strip or ink.
    #[prop(default)]
    pub variant: Prop<LatencyHistogramVariant>,
}

/// The looks of [`LatencyHistogram`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LatencyHistogramVariant {
    /// A strip.
    #[default]
    Strip,
    /// Ink.
    Ink,
}

/// how long requests take: the median, p95 and p99, and every request's time as a histogram.
#[component]
pub fn LatencyHistogram(props: LatencyHistogramProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rank = move |q: f64| props.samples.with(|s| { let mut v = s.clone(); v.sort_by(|a, b| a.total_cmp(b)); v.get(((v.len() as f64 - 1.0) * q).round().max(0.0) as usize).copied().unwrap_or(0.0) });
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::LH_TITLE()).items(split(copy::LH_TERMS()))
                        .values(Prop::bind(move || [0.5, 0.95, 0.99].iter().map(|&q| SharedString::from(copy::LH_MS().replace("{n}", &format!("{:.0}", rank(q))))).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { LatencyHistogramVariant::Strip => KpiStripVariant::Strip, LatencyHistogramVariant::Ink => KpiStripVariant::Ink }))
                )
                .child(
                    bar_chart().label(copy::LH_CHART()).series(split(copy::LH_SERIES())).values(Prop::bind(move || vec![props.samples.get()])).unit(copy::LH_UNIT()).variant(BarChartVariant::Histogram)
                )
        })
    })
}
