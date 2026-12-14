//! 2318 SolarFarmLayout: the solar farm by block: each block as a tile with its output, to open. (compose df1b3680)

use ely_nsh_base::{CardGridVariant, HeadingVariant, StackVariant, card_grid, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SolarFarmLayout`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SolarFarmLayoutProps {
    /// Each block.
    #[prop(default)]
    pub blocks: Prop<Vec<SharedString>>,
    /// Each block's output.
    #[prop(default)]
    pub outputs: Prop<Vec<SharedString>>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<SolarFarmLayoutVariant>,
}

/// The looks of [`SolarFarmLayout`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SolarFarmLayoutVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`SolarFarmLayout`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SolarFarmLayoutEvent {
    /// A block was opened.
    #[args(block)]
    Open(u32),
}

/// the solar farm by block: each block as a tile with its output, to open.
#[component]
pub fn SolarFarmLayout(props: SolarFarmLayoutProps, cx: Scope<SolarFarmLayoutEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::SF_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    card_grid().label(copy::SF_BLOCKS()).titles(props.blocks).meta(props.outputs)
                        .variant(Prop::bind(move || match props.variant.get() { SolarFarmLayoutVariant::Grid => CardGridVariant::Grid, SolarFarmLayoutVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| cx.emit(SolarFarmLayoutEvent::Open(*i)))
                )
        })
    })
}
