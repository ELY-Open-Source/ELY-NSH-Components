//! 0431 BacktestReport: a strategy's backtest: headline statistics in a strip, equity against the benchmark and the monthly returns on a heat grid. (compose b5d59089)

use ely_nsh_base::{HeatmapVariant, KpiStripVariant, LineChartVariant, StackVariant, heatmap, kpi_strip, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BacktestReport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BacktestReportProps {
    /// CAGR, Sharpe, max drawdown, win rate and trades, as the caller writes them.
    #[prop(default)]
    pub stats: Prop<Vec<SharedString>>,
    /// Strategy and benchmark equity.
    #[prop(default)]
    pub equity: Prop<Vec<Vec<f64>>>,
    /// Date labels.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// Year labels for the grid.
    #[prop(default)]
    pub years: Prop<Vec<SharedString>>,
    /// Per year, twelve monthly returns.
    #[prop(default)]
    pub monthly: Prop<Vec<Vec<f64>>>,
    /// Strip or ink statistics.
    #[prop(default)]
    pub variant: Prop<BacktestReportVariant>,
}

/// The looks of [`BacktestReport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BacktestReportVariant {
    /// A ruled strip.
    #[default]
    Strip,
    /// An inverted strip.
    Ink,
}

/// a strategy's backtest: headline statistics in a strip, equity against the benchmark and the monthly returns on a heat grid.
#[component]
pub fn BacktestReport(props: BacktestReportProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::BT_STATS()).items(split(copy::BT_STAT_NAMES())).values(props.stats)
                        .variant(Prop::bind(move || match props.variant.get() { BacktestReportVariant::Strip => KpiStripVariant::Strip, BacktestReportVariant::Ink => KpiStripVariant::Ink }))
                )
                .child(
                    line_chart().label(copy::BT_EQUITY()).series(split(copy::BT_SERIES())).values(props.equity).ticks(props.ticks).unit(copy::BT_UNIT()).variant(LineChartVariant::Line)
                )
                .child(
                    heatmap().label(copy::BT_MONTHLY()).rows(props.years).columns(split(copy::BT_MONTHS())).values(props.monthly).legend(split(copy::BT_LEGEND())).variant(HeatmapVariant::Cells)
                )
        })
    })
}
