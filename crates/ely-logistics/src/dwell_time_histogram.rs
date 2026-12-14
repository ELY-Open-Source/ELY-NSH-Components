//! 0815 DwellTimeHistogram: how long trailers sit in the yard, as a histogram of dwell hours, with the median and the share over the target as readings. (compose ad5a89da)

use ely_nsh_base::{BarChartVariant, KpiStripVariant, StackVariant, bar_chart, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DwellTimeHistogram`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DwellTimeHistogramProps {
    /// The hour bands.
    #[prop(default)]
    pub buckets: Prop<Vec<SharedString>>,
    /// Trailers in each band.
    #[prop(default)]
    pub counts: Prop<Vec<f64>>,
    /// Median dwell and share over target.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// A histogram or grouped bars.
    #[prop(default)]
    pub variant: Prop<DwellTimeHistogramVariant>,
}

/// The looks of [`DwellTimeHistogram`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DwellTimeHistogramVariant {
    /// A histogram.
    #[default]
    Histogram,
    /// Grouped bars.
    Grouped,
}

/// how long trailers sit in the yard, as a histogram of dwell hours, with the median and the share over the target as readings.
#[component]
pub fn DwellTimeHistogram(props: DwellTimeHistogramProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::DH_READINGS()).items(split(copy::DH_NAMES())).values(props.values).variant(KpiStripVariant::Ink)
                )
                .child(
                    bar_chart().label(copy::DH_CHART()).series(split(copy::DH_SERIES())).categories(props.buckets).values(Prop::bind(move || vec![props.counts.get()])).unit(copy::DH_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { DwellTimeHistogramVariant::Histogram => BarChartVariant::Histogram, DwellTimeHistogramVariant::Grouped => BarChartVariant::Grouped }))
                )
        })
    })
}
