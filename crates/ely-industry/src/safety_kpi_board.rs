//! 2275 SafetyKpiBoard: the safety board: days without a lost-time injury on big wheels, the recordable and lost-time rates with near misses, and the trend of incidents. (compose 247baaca)

use ely_nsh_base::{CounterVariant, Size, SparklineVariant, StackVariant, counter, kpi_strip, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SafetyKpiBoard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SafetyKpiBoardProps {
    /// Days without a lost-time injury.
    #[prop(default)]
    pub days: Prop<u32>,
    /// Recordable rate, lost-time rate and near misses.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Incidents per month, oldest first.
    #[prop(default)]
    pub trend: Prop<Vec<f64>>,
    /// Cells or ink wheels.
    #[prop(default)]
    pub variant: Prop<SafetyKpiBoardVariant>,
}

/// The looks of [`SafetyKpiBoard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SafetyKpiBoardVariant {
    /// Cells.
    #[default]
    Cells,
    /// Ink.
    Ink,
}

/// the safety board: days without a lost-time injury on big wheels, the recordable and lost-time rates with near misses, and the trend of incidents.
#[component]
pub fn SafetyKpiBoard(props: SafetyKpiBoardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    counter().label(copy::SK_DAYS()).value(props.days).places(4u32).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { SafetyKpiBoardVariant::Cells => CounterVariant::Cells, SafetyKpiBoardVariant::Ink => CounterVariant::Ink }))
                )
                .child(
                    kpi_strip().label(copy::SK_RATES()).items(split(copy::SK_TERMS())).values(props.figures)
                )
                .child(
                    sparkline().label(copy::SK_TREND()).values(props.trend).variant(SparklineVariant::Bars)
                )
        })
    })
}
