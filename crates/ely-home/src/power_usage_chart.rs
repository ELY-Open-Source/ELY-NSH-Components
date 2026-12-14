//! 1559 PowerUsageChart: the home's power over a day, week or month, this period against the last. (compose 7fde77d6)

use ely_nsh_base::{LineChartVariant, SegmentedControlVariant, Size, StackVariant, line_chart, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PowerUsageChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PowerUsageChartProps {
    /// This period and the last, one value per tick, in kW.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The tick names along the bottom.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The range: 0 day, 1 week, 2 month.
    #[prop(default)]
    pub range: Prop<u32>,
    /// A line or area.
    #[prop(default)]
    pub variant: Prop<PowerUsageChartVariant>,
}

/// The looks of [`PowerUsageChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PowerUsageChartVariant {
    /// A line.
    #[default]
    Line,
    /// An area.
    Area,
}

/// What a [`PowerUsageChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PowerUsageChartEvent {
    /// Another range was chosen.
    #[args(range)]
    Range(u32),
}

/// the home's power over a day, week or month, this period against the last.
#[component]
pub fn PowerUsageChart(props: PowerUsageChartProps, cx: Scope<PowerUsageChartEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::PU_RANGE()).items(split(copy::PU_RANGES())).value(props.range).size(Size::Small).variant(SegmentedControlVariant::Outline).on_change(move |i: &u32| cx.emit(PowerUsageChartEvent::Range(*i)))
                )
                .child(
                    line_chart().label(copy::PU_LABEL()).series(split(copy::PU_SERIES())).values(props.values).ticks(props.ticks).unit(copy::PU_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { PowerUsageChartVariant::Line => LineChartVariant::Line, PowerUsageChartVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
