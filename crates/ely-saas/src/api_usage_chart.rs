//! 1130 ApiUsageChart: calls to a workspace's API over time: totals and the error share on a strip, calls per day traced by outcome, and the share of the rate limit used. (compose 3f0af7ff)

use ely_nsh_base::{KpiStripVariant, LineChartVariant, PanelVariant, ProgressBarVariant, Size, kpi_strip, line_chart, panel, progress_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ApiUsageChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ApiUsageChartProps {
    /// The days.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// Successful calls per day.
    #[prop(default)]
    pub ok: Prop<Vec<f64>>,
    /// Calls refused as the caller's fault per day.
    #[prop(default)]
    pub client: Prop<Vec<f64>>,
    /// Calls that failed on the server per day.
    #[prop(default)]
    pub server: Prop<Vec<f64>>,
    /// The calls allowed per day.
    #[prop(default)]
    pub limit: Prop<f64>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<ApiUsageChartVariant>,
}

/// The looks of [`ApiUsageChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ApiUsageChartVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// calls to a workspace's API over time: totals and the error share on a strip, calls per day traced by outcome, and the share of the rate limit used.
#[component]
pub fn ApiUsageChart(props: ApiUsageChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let sum = |v: &Vec<f64>| v.iter().sum::<f64>();
            let totals = move || { let (a, b, c) = (props.ok.with(sum), props.client.with(sum), props.server.with(sum)); let all = a + b + c;
                vec![SharedString::from(format!("{all:.0}")), SharedString::from(format!("{:.1}%", if all > 0.0 { (b + c) / all * 100.0 } else { 0.0 })), SharedString::from(format!("{c:.0}"))] };
            let peak = move || { let n = props.ok.with(|v| v.len()); (0..n).map(|i| props.ok.with(|v| v[i]) + props.client.with(|v| v.get(i).copied().unwrap_or(0.0)) + props.server.with(|v| v.get(i).copied().unwrap_or(0.0))).fold(0.0, f64::max) };
            panel().title(copy::AU_TITLE()).meta(copy::AU_META()).variant(PanelVariant::Ink)
                .child(
                    kpi_strip().label(copy::AU_TOTALS()).items(split(copy::AU_ITEMS())).values(Prop::bind(totals)).variant(KpiStripVariant::Ink)
                )
                .child(
                    line_chart().label(copy::AU_CHART()).series(split(copy::AU_SERIES())).ticks(props.ticks).unit(copy::AU_UNIT())
                        .values(Prop::bind(move || vec![props.ok.get(), props.client.get(), props.server.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { ApiUsageChartVariant::Line => LineChartVariant::Line, ApiUsageChartVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    progress_bar().label(copy::AU_LIMIT()).format(copy::AU_LIMIT_FORMAT()).variant(ProgressBarVariant::Cells).size(Size::Small)
                        .value(Prop::bind(move || if props.limit.get() > 0.0 { (peak() / props.limit.get() * 100.0).min(100.0) } else { 0.0 }))
                )
        })
    })
}
