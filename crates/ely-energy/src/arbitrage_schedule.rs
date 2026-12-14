//! 2347 ArbitrageSchedule: price arbitrage: the expected margin, the price each hour, and when to charge and discharge against it. (compose df1b3680)

use ely_nsh_base::{BarChartVariant, LineChartVariant, NumberDisplayVariant, StackVariant, bar_chart, line_chart, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ArbitrageSchedule`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ArbitrageScheduleProps {
    /// The expected margin.
    #[prop(default)]
    pub margin: Prop<f64>,
    /// The hours.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// The price each hour.
    #[prop(default)]
    pub prices: Prop<Vec<f64>>,
    /// The power each hour; charging below zero.
    #[prop(default)]
    pub plan: Prop<Vec<f64>>,
    /// A line or an area.
    #[prop(default)]
    pub variant: Prop<ArbitrageScheduleVariant>,
}

/// The looks of [`ArbitrageSchedule`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ArbitrageScheduleVariant {
    /// A line.
    #[default]
    Line,
    /// An area.
    Area,
}

/// price arbitrage: the expected margin, the price each hour, and when to charge and discharge against it.
#[component]
pub fn ArbitrageSchedule(props: ArbitrageScheduleProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    number_display().value(props.margin).decimals(0).label(copy::AS_MARGIN()).unit(copy::AS_CURRENCY()).variant(NumberDisplayVariant::Delta)
                )
                .child(
                    line_chart().label(copy::AS_PRICE()).series(split(copy::AS_PRICE_SERIES())).values(Prop::bind(move || vec![props.prices.get()])).ticks(props.hours).unit(copy::AS_PRICE_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { ArbitrageScheduleVariant::Line => LineChartVariant::Line, ArbitrageScheduleVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    bar_chart().label(copy::AS_PLAN()).series(split(copy::AS_PLAN_SERIES())).values(Prop::bind(move || vec![props.plan.get()])).categories(props.hours).unit(copy::AS_KW()).variant(BarChartVariant::Grouped)
                )
        })
    })
}
