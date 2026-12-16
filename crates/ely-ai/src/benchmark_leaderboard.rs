//! 2602 BenchmarkLeaderboard: a benchmark leaderboard: the benchmark to rank by, the top models' scores as bars, and every model ranked with its score. (compose 20975926)

use ely_nsh_base::{BarChartVariant, DataTableVariant, SegmentedNavVariant, Size, StackVariant, bar_chart, data_table, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BenchmarkLeaderboard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BenchmarkLeaderboardProps {
    /// The benchmarks.
    #[prop(default)]
    pub benchmarks: Prop<Vec<SharedString>>,
    /// The models.
    #[prop(default)]
    pub models: Prop<Vec<SharedString>>,
    /// Each model's score on each benchmark.
    #[prop(default)]
    pub scores: Prop<Vec<Vec<f64>>>,
    /// Strip or open.
    #[prop(default)]
    pub variant: Prop<BenchmarkLeaderboardVariant>,
}

/// The looks of [`BenchmarkLeaderboard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BenchmarkLeaderboardVariant {
    /// A strip.
    #[default]
    Strip,
    /// Open.
    Open,
}

/// What a [`BenchmarkLeaderboard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BenchmarkLeaderboardEvent {
    /// A benchmark was picked.
    #[args(benchmark)]
    Bench(u32),
    /// A model was opened.
    #[args(model)]
    Open(u32),
}

/// a benchmark leaderboard: the benchmark to rank by, the top models' scores as bars, and every model ranked with its score.
#[component]
pub fn BenchmarkLeaderboard(props: BenchmarkLeaderboardProps, cx: Scope<BenchmarkLeaderboardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let bench = signal(0u32);
            let ranked = move || { let b = bench.get() as usize; let mut r = props.models.with(|m| m.iter().enumerate().map(|(i, n)| (n.clone(), props.scores.with(|s| s.get(i).and_then(|v| v.get(b)).copied().unwrap_or(0.0)), i)).collect::<Vec<_>>()); r.sort_by(|a, c| c.1.total_cmp(&a.1)); r };
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::BL_BENCH()).items(props.benchmarks).current(Prop::bind(move || bench.get()))
                        .variant(Prop::bind(move || match props.variant.get() { BenchmarkLeaderboardVariant::Strip => SegmentedNavVariant::Strip, BenchmarkLeaderboardVariant::Open => SegmentedNavVariant::Open }))
                        .on_change(move |i: &u32| { bench.set(*i); cx.emit(BenchmarkLeaderboardEvent::Bench(*i)) })
                )
                .child(
                    bar_chart().label(copy::BL_TOP()).series(split(copy::BL_SERIES())).unit(copy::BL_UNIT()).variant(BarChartVariant::Grouped)
                        .categories(Prop::bind(move || ranked().into_iter().take(5).map(|r| r.0).collect::<Vec<_>>()))
                        .values(Prop::bind(move || vec![ranked().into_iter().take(5).map(|r| r.1).collect::<Vec<_>>()]))
                )
                .child(
                    data_table().label(copy::BL_TITLE()).columns(split(copy::BL_COLUMNS())).empty(copy::BL_EMPTY()).sort(copy::BL_SORT()).variant(DataTableVariant::Ledger).size(Size::Small)
                        .rows(Prop::bind(move || ranked().into_iter().enumerate().map(|(k, r)| vec![SharedString::from((k + 1).to_string()), r.0, SharedString::from(format!("{:.1}", r.1))]).collect::<Vec<_>>()))
                        .on_select(move |i: &u32| if let Some(r) = ranked().get(*i as usize) { cx.emit(BenchmarkLeaderboardEvent::Open(r.2 as u32)) })
                )
        })
    })
}
