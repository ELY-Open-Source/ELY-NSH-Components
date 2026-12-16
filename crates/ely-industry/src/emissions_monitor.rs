//! 2285 EmissionsMonitor: the stack emissions monitor: a pollutant over the day against its permit limit, the share of the year's permit used, and a warning when a reading crosses the limit. (compose 247baaca)

use ely_nsh_base::{CalloutVariant, HeadingVariant, LineChartVariant, ProgressBarVariant, StackVariant, callout, heading, line_chart, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EmissionsMonitor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EmissionsMonitorProps {
    /// The pollutant watched.
    #[prop(default)]
    pub pollutant: Prop<SharedString>,
    /// Each hour.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The reading each hour.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// The permit limit.
    #[prop(default)]
    pub limit: Prop<f64>,
    /// The year's permit used, 0 to 100 percent.
    #[prop(default)]
    pub used: Prop<f64>,
    /// Line or area.
    #[prop(default)]
    pub variant: Prop<EmissionsMonitorVariant>,
}

/// The looks of [`EmissionsMonitor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EmissionsMonitorVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// the stack emissions monitor: a pollutant over the day against its permit limit, the share of the year's permit used, and a warning when a reading crosses the limit.
#[component]
pub fn EmissionsMonitor(props: EmissionsMonitorProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.pollutant).variant(HeadingVariant::Section)
                )
                .child(
                    line_chart().label(copy::EI_TITLE()).series(split(copy::EI_SERIES())).ticks(props.ticks).unit(copy::EI_UNIT())
                        .values(Prop::bind(move || vec![props.values.get(), vec![props.limit.get(); props.values.with(|v| v.len())]]))
                        .variant(Prop::bind(move || match props.variant.get() { EmissionsMonitorVariant::Line => LineChartVariant::Line, EmissionsMonitorVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    progress_bar().label(copy::EI_PERMIT()).value(props.used).format(copy::EI_PERCENT()).variant(ProgressBarVariant::Cells)
                )
                .child(
                    dynamic(move || props.values.with(|v| v.iter().any(|x| *x > props.limit.get())).then(|| callout().title(copy::EI_OVER()).body(copy::EI_OVER_BODY()).variant(CalloutVariant::Warning)))
                )
        })
    })
}
