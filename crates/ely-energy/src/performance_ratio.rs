//! 2322 PerformanceRatio: the performance ratio: today's ratio in a ring, expected and actual yield, and the ratio day by day. (compose df1b3680)

use ely_nsh_base::{BarChartVariant, DescriptionListVariant, ProgressRingVariant, StackVariant, bar_chart, description_list, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PerformanceRatio`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PerformanceRatioProps {
    /// Today's performance ratio, in percent.
    #[prop(default)]
    pub ratio: Prop<f64>,
    /// Expected and actual yield.
    #[prop(default)]
    pub yields: Prop<Vec<SharedString>>,
    /// The days.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// The ratio each day.
    #[prop(default)]
    pub history: Prop<Vec<f64>>,
    /// Ticks or segments.
    #[prop(default)]
    pub variant: Prop<PerformanceRatioVariant>,
}

/// The looks of [`PerformanceRatio`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PerformanceRatioVariant {
    /// Ticks.
    #[default]
    Ticks,
    /// Segments.
    Segments,
}

/// the performance ratio: today's ratio in a ring, expected and actual yield, and the ratio day by day.
#[component]
pub fn PerformanceRatio(props: PerformanceRatioProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            progress_ring().label(copy::PR_TODAY()).value(props.ratio).format(copy::PR_FORMAT())
                                .variant(Prop::bind(move || match props.variant.get() { PerformanceRatioVariant::Ticks => ProgressRingVariant::Ticks, PerformanceRatioVariant::Segments => ProgressRingVariant::Segments }))
                        )
                        .child(
                            description_list().title(copy::PR_YIELD()).terms(split(copy::PR_TERMS())).details(props.yields).variant(DescriptionListVariant::Rows)
                        )
                )
                .child(
                    bar_chart().label(copy::PR_HISTORY()).series(split(copy::PR_SERIES())).values(Prop::bind(move || vec![props.history.get()])).categories(props.days).unit(copy::PR_PERCENT()).variant(BarChartVariant::Grouped)
                )
        })
    })
}
