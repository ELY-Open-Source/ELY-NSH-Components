//! 2227 CycleTimeChart: cycle times by station: each station's spread of cycle times as a box, the takt time on a readout, and how many stations run over it. (compose 0b56c0d9)

use ely_nsh_base::{BoxPlotVariant, CaptionVariant, MonoReadoutVariant, StackVariant, box_plot, caption, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CycleTimeChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CycleTimeChartProps {
    /// Each station.
    #[prop(default)]
    pub stations: Prop<Vec<SharedString>>,
    /// Each station's cycle times, in seconds.
    #[prop(default)]
    pub samples: Prop<Vec<Vec<f64>>>,
    /// The takt time, in seconds.
    #[prop(default)]
    pub takt: Prop<f64>,
    /// Boxes or points.
    #[prop(default)]
    pub variant: Prop<CycleTimeChartVariant>,
}

/// The looks of [`CycleTimeChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CycleTimeChartVariant {
    /// Boxes.
    #[default]
    Box,
    /// Points.
    Points,
}

/// cycle times by station: each station's spread of cycle times as a box, the takt time on a readout, and how many stations run over it.
#[component]
pub fn CycleTimeChart(props: CycleTimeChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let over = move || props.samples.with(|s| s.iter().filter(|v| !v.is_empty() && v.iter().sum::<f64>() / v.len() as f64 > props.takt.get()).count());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::CT_TAKT()).value(Prop::bind(move || SharedString::from(format!("{:.1}", props.takt.get())))).unit(copy::CT_SECONDS()).places(5u32).variant(MonoReadoutVariant::Frame)
                        )
                        .child(
                            caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::CT_OVER().replace("{n}", &over().to_string()))))
                        )
                )
                .child(
                    box_plot().label(copy::CT_TITLE()).groups(props.stations).values(props.samples).unit(copy::CT_SECONDS())
                        .variant(Prop::bind(move || match props.variant.get() { CycleTimeChartVariant::Box => BoxPlotVariant::Box, CycleTimeChartVariant::Points => BoxPlotVariant::Points }))
                )
        })
    })
}
