//! 2595 TokenUsageChart: tokens used over time: the total for the range picked, and input and output tokens each day as bars. (compose 20975926)

use ely_nsh_base::{BarChartVariant, MonoReadoutVariant, Size, StackVariant, bar_chart, mono_readout, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TokenUsageChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TokenUsageChartProps {
    /// The days.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Input tokens each day, in thousands.
    #[prop(default)]
    pub input: Prop<Vec<f64>>,
    /// Output tokens each day, in thousands.
    #[prop(default)]
    pub output: Prop<Vec<f64>>,
    /// Stacked or grouped bars.
    #[prop(default)]
    pub variant: Prop<TokenUsageChartVariant>,
}

/// The looks of [`TokenUsageChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TokenUsageChartVariant {
    /// Stacked.
    #[default]
    Stacked,
    /// Grouped.
    Grouped,
}

/// What a [`TokenUsageChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TokenUsageChartEvent {
    /// A range was picked.
    #[args(range)]
    Range(u32),
}

/// tokens used over time: the total for the range picked, and input and output tokens each day as bars.
#[component]
pub fn TokenUsageChart(props: TokenUsageChartProps, cx: Scope<TokenUsageChartEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let range = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::TU_RANGE()).items(split(copy::TU_RANGES())).value(Prop::bind(move || range.get())).size(Size::Small)
                        .on_change(move |i: &u32| { range.set(*i); cx.emit(TokenUsageChartEvent::Range(*i)) })
                )
                .child(
                    mono_readout().label(copy::TU_TOTAL()).unit(copy::TU_K()).places(8u32).variant(MonoReadoutVariant::Lcd)
                        .value(Prop::bind(move || SharedString::from(format!("{:.0}", props.input.with(|i| i.iter().sum::<f64>()) + props.output.with(|o| o.iter().sum::<f64>())))))
                )
                .child(
                    bar_chart().label(copy::TU_CHART()).series(split(copy::TU_SERIES())).categories(props.days).unit(copy::TU_K())
                        .values(Prop::bind(move || vec![props.input.get(), props.output.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { TokenUsageChartVariant::Stacked => BarChartVariant::Stacked, TokenUsageChartVariant::Grouped => BarChartVariant::Grouped }))
                )
        })
    })
}
