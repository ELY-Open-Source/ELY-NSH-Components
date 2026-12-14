//! 0409 BenchmarkCompare: the portfolio's return against a chosen benchmark on one chart, the excess return and tracking figures in a strip. (compose b5d59089)

use ely_nsh_base::{LineChartVariant, PanelVariant, Size, dropdown_menu, kpi_strip, line_chart, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BenchmarkCompare`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BenchmarkCompareProps {
    /// Cumulative return through the period, percent.
    #[prop(default)]
    pub portfolio: Prop<Vec<f64>>,
    /// Per benchmark, its cumulative return.
    #[prop(default)]
    pub benchmarks: Prop<Vec<Vec<f64>>>,
    /// Benchmark names.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Date labels.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The benchmark shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Line or area.
    #[prop(default)]
    pub variant: Prop<BenchmarkCompareVariant>,
}

/// The looks of [`BenchmarkCompare`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BenchmarkCompareVariant {
    /// Lines.
    #[default]
    Line,
    /// The portfolio filled.
    Area,
}

/// What a [`BenchmarkCompare`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BenchmarkCompareEvent {
    /// Another benchmark was chosen.
    #[args(index)]
    Benchmark(u32),
}

/// the portfolio's return against a chosen benchmark on one chart, the excess return and tracking figures in a strip.
#[component]
pub fn BenchmarkCompare(props: BenchmarkCompareProps, cx: Scope<BenchmarkCompareEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pick = signal(0u32);
            effect(move || pick.set(props.value.get()));
            let bench = move || props.benchmarks.with(|b| b.get(pick.get() as usize).cloned().unwrap_or_default());
            let last = |v: &[f64]| v.last().copied().unwrap_or_default();
            let stats = move || { let p = props.portfolio.get(); let b = bench(); vec![format!("{:+.2}", last(&p)).into(), format!("{:+.2}", last(&b)).into(), format!("{:+.2}", last(&p) - last(&b)).into()] };
            panel().title(copy::BC_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    dropdown_menu().label(copy::BC_BENCHMARK()).trigger(copy::BC_BENCHMARK()).items(props.names).value(Prop::bind(move || pick.get())).size(Size::Small)
                        .on_change(move |i: &u32| { pick.set(*i); cx.emit(BenchmarkCompareEvent::Benchmark(*i)); })
                )
                .child(
                    line_chart().label(copy::BC_TITLE()).ticks(props.ticks).unit(copy::BC_UNIT())
                        .series(Prop::bind(move || vec![SharedString::from(copy::BC_PORTFOLIO()), props.names.with(|n| n.get(pick.get() as usize).cloned().unwrap_or_default())]))
                        .values(Prop::bind(move || vec![props.portfolio.get(), bench()]))
                        .variant(Prop::bind(move || match props.variant.get() { BenchmarkCompareVariant::Line => LineChartVariant::Line, BenchmarkCompareVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    kpi_strip().label(copy::BC_STATS()).items(ely_nsh_base::copy::parts(copy::BC_STAT_NAMES()).into_iter().map(SharedString::from).collect::<Vec<_>>()).values(Prop::bind(stats))
                )
        })
    })
}
