//! 2350 EnergyThroughput: energy through the battery: the energy charged and discharged, and where it came from and went as flows. (compose df1b3680)

use ely_nsh_base::{HeadingVariant, KpiStripVariant, SankeyChartVariant, StackVariant, heading, kpi_strip, sankey_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EnergyThroughput`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EnergyThroughputProps {
    /// Charged, discharged and lost.
    #[prop(default)]
    pub totals: Prop<Vec<SharedString>>,
    /// The sources and sinks.
    #[prop(default)]
    pub nodes: Prop<Vec<SharedString>>,
    /// Each flow: from, to and energy.
    #[prop(default)]
    pub links: Prop<Vec<Vec<f64>>>,
    /// Flows or ruled.
    #[prop(default)]
    pub variant: Prop<EnergyThroughputVariant>,
}

/// The looks of [`EnergyThroughput`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EnergyThroughputVariant {
    /// Flows.
    #[default]
    Flow,
    /// Ruled.
    Ruled,
}

/// energy through the battery: the energy charged and discharged, and where it came from and went as flows.
#[component]
pub fn EnergyThroughput(props: EnergyThroughputProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::ET_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    kpi_strip().label(copy::ET_TOTALS()).items(split(copy::ET_ITEMS())).values(props.totals).variant(KpiStripVariant::Strip)
                )
                .child(
                    sankey_chart().label(copy::ET_FLOWS()).nodes(props.nodes).links(props.links).unit(copy::ET_MWH())
                        .variant(Prop::bind(move || match props.variant.get() { EnergyThroughputVariant::Flow => SankeyChartVariant::Flow, EnergyThroughputVariant::Ruled => SankeyChartVariant::Ruled }))
                )
        })
    })
}
