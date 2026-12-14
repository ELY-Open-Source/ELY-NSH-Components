//! 0416 DrawdownChart: how far below its peak the account has been, as an area under zero, the worst drawdown and recovery time read out. (compose b5d59089)

use ely_nsh_base::{LineChartVariant, NumberDisplayVariant, PanelVariant, Size, StackVariant, line_chart, mono_readout, number_display, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DrawdownChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DrawdownChartProps {
    /// Equity through the period.
    #[prop(default)]
    pub equity: Prop<Vec<f64>>,
    /// Date labels.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// Area or line.
    #[prop(default)]
    pub variant: Prop<DrawdownChartVariant>,
}

/// The looks of [`DrawdownChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DrawdownChartVariant {
    /// The drawdown filled.
    #[default]
    Area,
    /// A line.
    Line,
}

/// how far below its peak the account has been, as an area under zero, the worst drawdown and recovery time read out.
#[component]
pub fn DrawdownChart(props: DrawdownChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let drawdown = move || props.equity.with(|e| { let mut peak = f64::MIN; e.iter().map(|v| { peak = peak.max(*v); if peak > 0.0 { 100.0 * (v - peak) / peak } else { 0.0 } }).collect::<Vec<_>>() });
            let worst = move || drawdown().into_iter().fold(0.0f64, f64::min);
            let under = move || drawdown().into_iter().fold((0u32, 0u32), |(run, best), d| if d < 0.0 { (run + 1, best.max(run + 1)) } else { (0, best) }).1;
            panel().title(copy::DD_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::DD_WORST()).value(Prop::bind(worst)).decimals(2u32).unit(copy::DD_PERCENT()).variant(NumberDisplayVariant::Delta)
                        )
                        .child(
                            mono_readout().label(copy::DD_LONGEST()).value(Prop::bind(move || SharedString::from(under().to_string()))).unit(copy::DD_PERIODS()).size(Size::Small)
                        )
                )
                .child(
                    line_chart().label(copy::DD_TITLE()).series(vec![SharedString::from(copy::DD_SERIES())]).ticks(props.ticks).unit(copy::DD_PERCENT())
                        .values(Prop::bind(move || vec![drawdown()]))
                        .variant(Prop::bind(move || match props.variant.get() { DrawdownChartVariant::Area => LineChartVariant::Area, DrawdownChartVariant::Line => LineChartVariant::Line }))
                )
        })
    })
}
