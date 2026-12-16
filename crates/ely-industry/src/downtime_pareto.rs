//! 2207 DowntimePareto: where the downtime went: minutes lost per reason as bars, largest first, with the total, the count of stops and the top reason. (compose 247baaca)

use ely_nsh_base::{BarChartVariant, StackVariant, bar_chart, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DowntimePareto`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DowntimeParetoProps {
    /// Each reason, largest first.
    #[prop(default)]
    pub reasons: Prop<Vec<SharedString>>,
    /// Minutes lost to each reason.
    #[prop(default)]
    pub minutes: Prop<Vec<f64>>,
    /// How many stops.
    #[prop(default)]
    pub stops: Prop<u32>,
    /// Grouped or histogram bars.
    #[prop(default)]
    pub variant: Prop<DowntimeParetoVariant>,
}

/// The looks of [`DowntimePareto`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DowntimeParetoVariant {
    /// Grouped bars.
    #[default]
    Grouped,
    /// A histogram.
    Histogram,
}

/// where the downtime went: minutes lost per reason as bars, largest first, with the total, the count of stops and the top reason.
#[component]
pub fn DowntimePareto(props: DowntimeParetoProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::DP_SUMMARY()).items(split(copy::DP_TERMS()))
                        .values(Prop::bind(move || vec![SharedString::from(copy::DP_MINUTES().replace("{n}", &format!("{:.0}", props.minutes.with(|m| m.iter().sum::<f64>())))), SharedString::from(props.stops.get().to_string()), props.reasons.with(|r| r.first().cloned().unwrap_or_default())]))
                )
                .child(
                    bar_chart().label(copy::DP_TITLE()).series(Prop::bind(move || vec![SharedString::from(copy::DP_LOST())])).values(Prop::bind(move || vec![props.minutes.get()])).categories(props.reasons).unit(copy::DP_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { DowntimeParetoVariant::Grouped => BarChartVariant::Grouped, DowntimeParetoVariant::Histogram => BarChartVariant::Histogram }))
                )
        })
    })
}
