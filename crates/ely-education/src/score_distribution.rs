//! 1036 ScoreDistribution: how a test's scores spread: how many fell in each band as a histogram, the spread by class as box plots, and the mean, median and standard deviation. (compose 0ca0a536)

use ely_nsh_base::{BarChartVariant, BoxPlotVariant, KpiStripVariant, StackVariant, bar_chart, box_plot, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScoreDistribution`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScoreDistributionProps {
    /// The score bands.
    #[prop(default)]
    pub bands: Prop<Vec<SharedString>>,
    /// Students in each band.
    #[prop(default)]
    pub counts: Prop<Vec<f64>>,
    /// The classes.
    #[prop(default)]
    pub classes: Prop<Vec<SharedString>>,
    /// Each class's scores.
    #[prop(default)]
    pub scores: Prop<Vec<Vec<f64>>>,
    /// Boxes or points.
    #[prop(default)]
    pub variant: Prop<ScoreDistributionVariant>,
}

/// The looks of [`ScoreDistribution`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScoreDistributionVariant {
    /// Boxes.
    #[default]
    Box,
    /// Points.
    Points,
}

/// how a test's scores spread: how many fell in each band as a histogram, the spread by class as box plots, and the mean, median and standard deviation.
#[component]
pub fn ScoreDistribution(props: ScoreDistributionProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let stats = move || props.scores.with(|s| { let mut all: Vec<f64> = s.iter().flatten().copied().collect(); all.sort_by(f64::total_cmp);
                let n = all.len().max(1) as f64; let mean = all.iter().sum::<f64>() / n; let mid = if all.is_empty() { 0.0 } else if all.len() % 2 == 1 { all[all.len() / 2] } else { (all[all.len() / 2 - 1] + all[all.len() / 2]) / 2.0 };
                let sd = (all.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n).sqrt();
                vec![format!("{mean:.1}").into(), format!("{mid:.1}").into(), format!("{sd:.1}").into()] });
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::SD2_STATS()).items(split(copy::SD2_ITEMS())).values(Prop::bind(stats)).variant(KpiStripVariant::Strip)
                )
                .child(
                    bar_chart().label(copy::SD2_BANDS()).series(vec![SharedString::from(copy::SD2_SERIES())]).categories(props.bands).values(Prop::bind(move || vec![props.counts.get()])).unit(copy::SD2_UNIT()).variant(BarChartVariant::Histogram)
                )
                .child(
                    box_plot().label(copy::SD2_CLASSES()).groups(props.classes).values(props.scores).unit(copy::SD2_POINTS())
                        .variant(Prop::bind(move || match props.variant.get() { ScoreDistributionVariant::Box => BoxPlotVariant::Box, ScoreDistributionVariant::Points => BoxPlotVariant::Points }))
                )
        })
    })
}
