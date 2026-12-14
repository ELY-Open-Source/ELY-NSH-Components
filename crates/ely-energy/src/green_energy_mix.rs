//! 2392 GreenEnergyMix: where the power comes from: the renewable share on a bar of lamps, and each source's share as tiles. (compose df1b3680)

use ely_nsh_base::{LedBarVariant, StackVariant, TreemapVariant, led_bar, stack, treemap};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GreenEnergyMix`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GreenEnergyMixProps {
    /// The renewable share, 0 to 1.
    #[prop(default)]
    pub renewable: Prop<f32>,
    /// The sources.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// Each source's share, in percent.
    #[prop(default)]
    pub shares: Prop<Vec<f64>>,
    /// Tiles or outlines.
    #[prop(default)]
    pub variant: Prop<GreenEnergyMixVariant>,
}

/// The looks of [`GreenEnergyMix`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GreenEnergyMixVariant {
    /// Tiles.
    #[default]
    Tiles,
    /// Outlines.
    Outline,
}

/// where the power comes from: the renewable share on a bar of lamps, and each source's share as tiles.
#[component]
pub fn GreenEnergyMix(props: GreenEnergyMixProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    led_bar().label(copy::GM_RENEWABLE()).value(props.renewable).readout(copy::GM_READOUT()).segments(16).variant(LedBarVariant::Dot)
                )
                .child(
                    treemap().label(copy::GM_TITLE()).items(props.sources).values(props.shares).unit(copy::GM_PERCENT())
                        .variant(Prop::bind(move || match props.variant.get() { GreenEnergyMixVariant::Tiles => TreemapVariant::Tiles, GreenEnergyMixVariant::Outline => TreemapVariant::Outline }))
                )
        })
    })
}
