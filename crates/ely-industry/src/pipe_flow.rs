//! 2187 PipeFlow: flow in a pipe: the line's name and rate, the recent rate as a trace, and the direction of flow to set. (compose 0b56c0d9)

use ely_nsh_base::{HeadingVariant, Size, SparklineVariant, StackVariant, heading, mono_readout, segmented_control, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PipeFlow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PipeFlowProps {
    /// The line.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The flow rate.
    #[prop(default)]
    pub rate: Prop<f64>,
    /// Recent rates, oldest first.
    #[prop(default)]
    pub history: Prop<Vec<f64>>,
    /// The rate unit.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// 0 forward, 1 reverse.
    #[prop(default)]
    pub direction: Prop<u32>,
    /// A line or bars.
    #[prop(default)]
    pub variant: Prop<PipeFlowVariant>,
}

/// The looks of [`PipeFlow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PipeFlowVariant {
    /// A line.
    #[default]
    Line,
    /// Bars.
    Bars,
}

/// What a [`PipeFlow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PipeFlowEvent {
    /// The direction was set.
    #[args(direction)]
    Direction(u32),
}

/// flow in a pipe: the line's name and rate, the recent rate as a trace, and the direction of flow to set.
#[component]
pub fn PipeFlow(props: PipeFlowProps, cx: Scope<PipeFlowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.name).variant(HeadingVariant::Section)
                        )
                        .child(
                            mono_readout().label(copy::PF_RATE()).value(Prop::bind(move || SharedString::from(format!("{:.1}", props.rate.get())))).unit(props.unit).places(6u32).size(Size::Small)
                        )
                )
                .child(
                    sparkline().label(copy::PF_TREND()).values(props.history).unit(props.unit)
                        .variant(Prop::bind(move || match props.variant.get() { PipeFlowVariant::Line => SparklineVariant::Line, PipeFlowVariant::Bars => SparklineVariant::Bars }))
                )
                .child(
                    segmented_control().label(copy::PF_DIRECTION()).items(split(copy::PF_DIRECTIONS())).value(props.direction).size(Size::Small)
                        .on_change(move |i: &u32| cx.emit(PipeFlowEvent::Direction(*i)))
                )
        })
    })
}
