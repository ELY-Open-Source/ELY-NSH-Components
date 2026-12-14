//! 1570 GasUsage: the gas meter: its reading in digit cells, and the gas used each day this month as a trace. (compose 7fde77d6)

use ely_nsh_base::{CounterVariant, Size, SparklineVariant, StackVariant, counter, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GasUsage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GasUsageProps {
    /// The meter reading in m³.
    #[prop(default)]
    pub reading: Prop<u32>,
    /// The gas used each day, in m³.
    #[prop(default)]
    pub days: Prop<Vec<f64>>,
    /// Cells or ink counter.
    #[prop(default)]
    pub variant: Prop<GasUsageVariant>,
}

/// The looks of [`GasUsage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GasUsageVariant {
    /// Cells.
    #[default]
    Cells,
    /// Ink.
    Ink,
}

/// the gas meter: its reading in digit cells, and the gas used each day this month as a trace.
#[component]
pub fn GasUsage(props: GasUsageProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    counter().label(copy::GU_METER()).value(props.reading).places(6)
                        .variant(Prop::bind(move || match props.variant.get() { GasUsageVariant::Cells => CounterVariant::Cells, GasUsageVariant::Ink => CounterVariant::Ink }))
                )
                .child(
                    sparkline().label(copy::GU_DAILY()).values(props.days).unit(copy::GU_UNIT()).variant(SparklineVariant::Bars).size(Size::Large)
                )
        })
    })
}
