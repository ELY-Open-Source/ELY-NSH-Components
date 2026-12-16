//! 0867 FluidBalanceChart: a patient's fluid balance: intake and output by hour as bars, the totals in and out, and the net balance signed. (compose 7c58d73b)

use ely_nsh_base::{BarChartVariant, NumberDisplayVariant, PanelVariant, StackVariant, bar_chart, number_display, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FluidBalanceChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FluidBalanceChartProps {
    /// The hours.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// Millilitres in each hour.
    #[prop(default)]
    pub intake: Prop<Vec<f64>>,
    /// Millilitres out each hour.
    #[prop(default)]
    pub output: Prop<Vec<f64>>,
    /// Grouped or stacked bars.
    #[prop(default)]
    pub variant: Prop<FluidBalanceChartVariant>,
}

/// The looks of [`FluidBalanceChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FluidBalanceChartVariant {
    /// Grouped bars.
    #[default]
    Grouped,
    /// Stacked bars.
    Stacked,
}

/// a patient's fluid balance: intake and output by hour as bars, the totals in and out, and the net balance signed.
#[component]
pub fn FluidBalanceChart(props: FluidBalanceChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let total_in = move || props.intake.with(|v| v.iter().sum::<f64>());
            let total_out = move || props.output.with(|v| v.iter().sum::<f64>());
            panel().title(copy::FB_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::FB_IN()).value(Prop::bind(total_in)).unit(copy::FB_ML())
                        )
                        .child(
                            number_display().label(copy::FB_OUT()).value(Prop::bind(total_out)).unit(copy::FB_ML())
                        )
                        .child(
                            number_display().label(copy::FB_NET()).value(Prop::bind(move || total_in() - total_out())).unit(copy::FB_ML()).variant(NumberDisplayVariant::Delta)
                        )
                )
                .child(
                    bar_chart().label(copy::FB_CHART()).series(split(copy::FB_SERIES())).categories(props.hours).unit(copy::FB_ML())
                        .values(Prop::bind(move || vec![props.intake.get(), props.output.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { FluidBalanceChartVariant::Grouped => BarChartVariant::Grouped, FluidBalanceChartVariant::Stacked => BarChartVariant::Stacked }))
                )
        })
    })
}
