//! 0371 SectorHeatmap: sectors as tiles sized by weight and shaded by the day's move, the scale on a legend. (compose b5d59089)

use ely_nsh_base::{ChartLegendVariant, PanelVariant, TreemapVariant, chart_legend, panel, treemap};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SectorHeatmap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SectorHeatmapProps {
    /// Sector names.
    #[prop(default)]
    pub sectors: Prop<Vec<SharedString>>,
    /// Market weight per sector.
    #[prop(default)]
    pub weights: Prop<Vec<f64>>,
    /// The day's move per sector, as the caller writes it.
    #[prop(default)]
    pub moves: Prop<Vec<SharedString>>,
    /// Tiles or outlined tiles.
    #[prop(default)]
    pub variant: Prop<SectorHeatmapVariant>,
}

/// The looks of [`SectorHeatmap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SectorHeatmapVariant {
    /// Filled tiles.
    #[default]
    Tiles,
    /// Outlined tiles.
    Outline,
}

/// sectors as tiles sized by weight and shaded by the day's move, the scale on a legend.
#[component]
pub fn SectorHeatmap(props: SectorHeatmapProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let legend: Vec<SharedString> = [copy::SH_DOWN(), copy::SH_FLAT(), copy::SH_UP()].map(SharedString::from).to_vec();
            let named = move || props.sectors.with(|s| s.iter().zip(props.moves.get()).map(|(n, m)| SharedString::from(format!("{n} {m}"))).collect::<Vec<_>>());
            panel().title(copy::SH_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    treemap().label(copy::SH_TITLE()).items(Prop::bind(named)).values(props.weights).unit(copy::SH_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { SectorHeatmapVariant::Tiles => TreemapVariant::Tiles, SectorHeatmapVariant::Outline => TreemapVariant::Outline }))
                )
                .child(
                    chart_legend().label(copy::SH_SCALE()).items(legend).variant(ChartLegendVariant::Row)
                )
        })
    })
}
