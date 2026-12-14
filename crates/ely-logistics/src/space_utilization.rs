//! 0809 SpaceUtilization: where the building's space goes: each use as a tile sized by its square metres, and the share of storage space filled on a ring. (compose ad5a89da)

use ely_nsh_base::{ProgressRingVariant, Size, StackVariant, TreemapVariant, progress_ring, stack, treemap};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SpaceUtilization`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SpaceUtilizationProps {
    /// The uses: storage, staging, offices and so on.
    #[prop(default)]
    pub uses: Prop<Vec<SharedString>>,
    /// Each use's square metres.
    #[prop(default)]
    pub areas: Prop<Vec<f64>>,
    /// Storage filled, 0 to 100.
    #[prop(default)]
    pub filled: Prop<f64>,
    /// Filled or outlined tiles.
    #[prop(default)]
    pub variant: Prop<SpaceUtilizationVariant>,
}

/// The looks of [`SpaceUtilization`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpaceUtilizationVariant {
    /// Filled tiles.
    #[default]
    Tiles,
    /// Outlined tiles.
    Outline,
}

/// where the building's space goes: each use as a tile sized by its square metres, and the share of storage space filled on a ring.
#[component]
pub fn SpaceUtilization(props: SpaceUtilizationProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Fold)
                .child(
                    treemap().label(copy::SU_MAP()).items(props.uses).values(props.areas).unit(copy::SU_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { SpaceUtilizationVariant::Tiles => TreemapVariant::Tiles, SpaceUtilizationVariant::Outline => TreemapVariant::Outline }))
                )
                .child(
                    progress_ring().label(copy::SU_FILLED()).value(props.filled).format(copy::SU_FORMAT()).size(Size::Large).variant(ProgressRingVariant::Segments)
                )
        })
    })
}
