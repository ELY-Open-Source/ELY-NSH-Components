//! 2334 HydroReservoir: a reservoir: the level between its floor and crest on a bar of lamps, inflow, outflow and head, and the level over the coming days. (compose df1b3680)

use ely_nsh_base::{HeadingVariant, KpiStripVariant, LedBarVariant, LineChartVariant, StackVariant, heading, kpi_strip, led_bar, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HydroReservoir`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HydroReservoirProps {
    /// The level between floor and crest, 0 to 1.
    #[prop(default)]
    pub level: Prop<f32>,
    /// Inflow, outflow and head.
    #[prop(default)]
    pub flows: Prop<Vec<SharedString>>,
    /// The days ahead.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// The forecast level each day, in metres.
    #[prop(default)]
    pub forecast: Prop<Vec<f64>>,
    /// Blocks or dots.
    #[prop(default)]
    pub variant: Prop<HydroReservoirVariant>,
}

/// The looks of [`HydroReservoir`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HydroReservoirVariant {
    /// Blocks.
    #[default]
    Block,
    /// Dots.
    Dot,
}

/// a reservoir: the level between its floor and crest on a bar of lamps, inflow, outflow and head, and the level over the coming days.
#[component]
pub fn HydroReservoir(props: HydroReservoirProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::HR_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    led_bar().label(copy::HR_LEVEL()).value(props.level).readout(copy::HR_READOUT()).segments(24)
                        .variant(Prop::bind(move || match props.variant.get() { HydroReservoirVariant::Block => LedBarVariant::Block, HydroReservoirVariant::Dot => LedBarVariant::Dot }))
                )
                .child(
                    kpi_strip().label(copy::HR_FLOWS()).items(split(copy::HR_ITEMS())).values(props.flows).variant(KpiStripVariant::Strip)
                )
                .child(
                    line_chart().label(copy::HR_FORECAST()).series(split(copy::HR_SERIES())).values(Prop::bind(move || vec![props.forecast.get()])).ticks(props.days).unit(copy::HR_METRES()).variant(LineChartVariant::Area)
                )
        })
    })
}
