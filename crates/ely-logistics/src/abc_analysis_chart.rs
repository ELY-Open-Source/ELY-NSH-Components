//! 0750 AbcAnalysisChart: SKUs ranked A, B and C: each class's share of stock value as a pie, how many SKUs fall in each as bars, and the cut-offs as readings. (compose ad5a89da)

use ely_nsh_base::{BarChartVariant, KpiStripVariant, PieChartVariant, StackVariant, bar_chart, kpi_strip, pie_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AbcAnalysisChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AbcAnalysisChartProps {
    /// Stock value in A, B and C.
    #[prop(default)]
    pub value: Prop<Vec<f64>>,
    /// SKUs in A, B and C.
    #[prop(default)]
    pub counts: Prop<Vec<f64>>,
    /// The value share each class stops at.
    #[prop(default)]
    pub cuts: Prop<Vec<SharedString>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// A pie or donut.
    #[prop(default)]
    pub variant: Prop<AbcAnalysisChartVariant>,
}

/// The looks of [`AbcAnalysisChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AbcAnalysisChartVariant {
    /// A pie.
    #[default]
    Pie,
    /// A donut.
    Donut,
}

/// SKUs ranked A, B and C: each class's share of stock value as a pie, how many SKUs fall in each as bars, and the cut-offs as readings.
#[component]
pub fn AbcAnalysisChart(props: AbcAnalysisChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::AB_CUTS()).items(split(copy::AB_CLASSES())).values(props.cuts).variant(KpiStripVariant::Strip)
                )
                .child(
                    stack().variant(StackVariant::Fold)
                        .child(
                            pie_chart().label(copy::AB_VALUE()).slices(split(copy::AB_CLASSES())).values(props.value).unit(props.currency).total(copy::AB_TOTAL())
                                .variant(Prop::bind(move || match props.variant.get() { AbcAnalysisChartVariant::Pie => PieChartVariant::Pie, AbcAnalysisChartVariant::Donut => PieChartVariant::Donut }))
                        )
                        .child(
                            bar_chart().label(copy::AB_COUNT()).series(split(copy::AB_SERIES())).categories(split(copy::AB_CLASSES())).values(Prop::bind(move || vec![props.counts.get()])).unit(copy::AB_UNIT()).variant(BarChartVariant::Grouped)
                        )
                )
        })
    })
}
