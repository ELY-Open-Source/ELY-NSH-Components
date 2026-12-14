//! 2331 DegradationTrend: module degradation: the yearly rate, a note once capacity falls below the warranty, and capacity against the warranty line by year. (compose df1b3680)

use ely_nsh_base::{CalloutVariant, LineChartVariant, NumberDisplayVariant, StackVariant, callout, line_chart, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DegradationTrend`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DegradationTrendProps {
    /// The degradation each year, in percent.
    #[prop(default)]
    pub rate: Prop<f64>,
    /// The years.
    #[prop(default)]
    pub years: Prop<Vec<SharedString>>,
    /// Capacity each year, in percent of new.
    #[prop(default)]
    pub measured: Prop<Vec<f64>>,
    /// The warranted capacity each year.
    #[prop(default)]
    pub warranty: Prop<Vec<f64>>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<DegradationTrendVariant>,
}

/// The looks of [`DegradationTrend`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DegradationTrendVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// module degradation: the yearly rate, a note once capacity falls below the warranty, and capacity against the warranty line by year.
#[component]
pub fn DegradationTrend(props: DegradationTrendProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let below = move || props.measured.with(|m| m.iter().zip(props.warranty.get()).any(|(a, w)| *a < w));
            let note = dynamic(move || if below() { callout().title(copy::DG_BELOW()).body(copy::DG_BELOW_BODY()).variant(CalloutVariant::Warning).into_element() } else { stack().into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    number_display().value(props.rate).decimals(2).label(copy::DG_RATE()).unit(copy::DG_PER_YEAR()).variant(NumberDisplayVariant::Delta)
                )
                .child(
                    note
                )
                .child(
                    line_chart().label(copy::DG_TITLE()).series(split(copy::DG_SERIES())).values(Prop::bind(move || vec![props.measured.get(), props.warranty.get()])).ticks(props.years).unit(copy::DG_PERCENT())
                        .variant(Prop::bind(move || match props.variant.get() { DegradationTrendVariant::Line => LineChartVariant::Line, DegradationTrendVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
