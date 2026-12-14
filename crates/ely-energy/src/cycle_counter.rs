//! 2344 CycleCounter: battery cycles: the full cycles so far on a counter, how much of the warranted cycles they use, and cycles each day. (compose df1b3680)

use ely_nsh_base::{CounterVariant, ProgressBarVariant, Size, SparklineVariant, StackVariant, counter, progress_bar, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CycleCounter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CycleCounterProps {
    /// Full cycles so far.
    #[prop(default)]
    pub cycles: Prop<u32>,
    /// The warranted cycles.
    #[prop(default)]
    pub limit: Prop<u32>,
    /// Cycles each day.
    #[prop(default)]
    pub daily: Prop<Vec<f64>>,
    /// Cells or ink.
    #[prop(default)]
    pub variant: Prop<CycleCounterVariant>,
}

/// The looks of [`CycleCounter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CycleCounterVariant {
    /// Cells.
    #[default]
    Cells,
    /// Ink.
    Ink,
}

/// battery cycles: the full cycles so far on a counter, how much of the warranted cycles they use, and cycles each day.
#[component]
pub fn CycleCounter(props: CycleCounterProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    counter().label(copy::CC_CYCLES()).value(props.cycles).places(5)
                        .variant(Prop::bind(move || match props.variant.get() { CycleCounterVariant::Cells => CounterVariant::Cells, CycleCounterVariant::Ink => CounterVariant::Ink }))
                )
                .child(
                    progress_bar().label(copy::CC_USED()).value(Prop::bind(move || { let l = props.limit.get(); if l == 0 { 0.0 } else { (f64::from(props.cycles.get()) / f64::from(l) * 100.0).min(100.0) } })).format(copy::CC_FORMAT()).variant(ProgressBarVariant::Cells)
                )
                .child(
                    sparkline().label(copy::CC_DAILY()).values(props.daily).unit(copy::CC_UNIT()).variant(SparklineVariant::Bars).size(Size::Large)
                )
        })
    })
}
