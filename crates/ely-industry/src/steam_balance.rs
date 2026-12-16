//! 2280 SteamBalance: the steam balance: steam flowing from boilers through the headers to the users and vents, the header pressure, and steam made, used and vented. (compose 247baaca)

use ely_nsh_base::{KpiStripVariant, MonoReadoutVariant, SankeyChartVariant, StackVariant, kpi_strip, mono_readout, sankey_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SteamBalance`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SteamBalanceProps {
    /// Boilers, headers, users and vents.
    #[prop(default)]
    pub nodes: Prop<Vec<SharedString>>,
    /// Each flow: from, to, tonnes per hour.
    #[prop(default)]
    pub links: Prop<Vec<Vec<f64>>>,
    /// The header pressure.
    #[prop(default)]
    pub pressure: Prop<SharedString>,
    /// Made, used and vented.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Flow or ruled.
    #[prop(default)]
    pub variant: Prop<SteamBalanceVariant>,
}

/// The looks of [`SteamBalance`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SteamBalanceVariant {
    /// Flow bands.
    #[default]
    Flow,
    /// Ruled bands.
    Ruled,
}

/// the steam balance: steam flowing from boilers through the headers to the users and vents, the header pressure, and steam made, used and vented.
#[component]
pub fn SteamBalance(props: SteamBalanceProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    mono_readout().label(copy::SB_HEADER()).value(props.pressure).unit(copy::SB_BAR()).places(5u32).variant(MonoReadoutVariant::Frame)
                )
                .child(
                    sankey_chart().label(copy::SB_TITLE()).nodes(props.nodes).links(props.links).unit(copy::SB_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { SteamBalanceVariant::Flow => SankeyChartVariant::Flow, SteamBalanceVariant::Ruled => SankeyChartVariant::Ruled }))
                )
                .child(
                    kpi_strip().label(copy::SB_TOTALS()).items(split(copy::SB_TERMS())).values(props.figures).variant(KpiStripVariant::Ink)
                )
        })
    })
}
