//! 1032 TimeOnTask: where study time went: total, daily average and longest focus as figures, minutes each day split by subject as stacked bars, and the share by subject as a ring. (compose 0ca0a536)

use ely_nsh_base::{BarChartVariant, KpiStripVariant, PieChartVariant, StackVariant, bar_chart, kpi_strip, pie_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TimeOnTask`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TimeOnTaskProps {
    /// Total, daily average and longest focus.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The days.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// The subjects.
    #[prop(default)]
    pub subjects: Prop<Vec<SharedString>>,
    /// Each subject's minutes per day.
    #[prop(default)]
    pub minutes: Prop<Vec<Vec<f64>>>,
    /// Stacked or grouped bars.
    #[prop(default)]
    pub variant: Prop<TimeOnTaskVariant>,
}

/// The looks of [`TimeOnTask`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TimeOnTaskVariant {
    /// Stacked.
    #[default]
    Stacked,
    /// Grouped.
    Grouped,
}

/// where study time went: total, daily average and longest focus as figures, minutes each day split by subject as stacked bars, and the share by subject as a ring.
#[component]
pub fn TimeOnTask(props: TimeOnTaskProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::TO_FIGURES()).items(split(copy::TO_ITEMS())).values(props.values).variant(KpiStripVariant::Ink)
                )
                .child(
                    bar_chart().label(copy::TO_DAILY()).series(props.subjects).categories(props.days).values(props.minutes).unit(copy::TO_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { TimeOnTaskVariant::Stacked => BarChartVariant::Stacked, TimeOnTaskVariant::Grouped => BarChartVariant::Grouped }))
                )
                .child(
                    pie_chart().label(copy::TO_SHARE()).slices(props.subjects).values(Prop::bind(move || props.minutes.with(|m| m.iter().map(|r| r.iter().sum::<f64>()).collect::<Vec<_>>()))).unit(copy::TO_UNIT()).total(copy::TO_TOTAL()).variant(PieChartVariant::Donut)
                )
        })
    })
}
