//! 2180 ProfilerOverlay: where the frame goes: the main numbers in a strip, each system's share of the frame as tiles, and a key to hold the capture still. (compose d6285785)

use ely_nsh_base::{KpiStripVariant, Size, StackVariant, TreemapVariant, kpi_strip, stack, toggle_button, treemap};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProfilerOverlay`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProfilerOverlayProps {
    /// The systems measured.
    #[prop(default)]
    pub systems: Prop<Vec<SharedString>>,
    /// Each system's time this frame, in milliseconds.
    #[prop(default)]
    pub ms: Prop<Vec<f64>>,
    /// CPU, GPU, draw calls and memory.
    #[prop(default)]
    pub readings: Prop<Vec<SharedString>>,
    /// Tiles or outlined tiles.
    #[prop(default)]
    pub variant: Prop<ProfilerOverlayVariant>,
}

/// The looks of [`ProfilerOverlay`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProfilerOverlayVariant {
    /// Tiles.
    #[default]
    Tiles,
    /// Outlined tiles.
    Outline,
}

/// What a [`ProfilerOverlay`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProfilerOverlayEvent {
    /// The capture was held or let run.
    #[args(held)]
    Hold(bool),
}

/// where the frame goes: the main numbers in a strip, each system's share of the frame as tiles, and a key to hold the capture still.
#[component]
pub fn ProfilerOverlay(props: ProfilerOverlayProps, cx: Scope<ProfilerOverlayEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::PO_TITLE()).items(split(copy::PO_TERMS())).values(props.readings).variant(KpiStripVariant::Ink)
                )
                .child(
                    treemap().label(copy::PO_SYSTEMS()).items(props.systems).values(props.ms).unit(copy::PO_MS())
                        .variant(Prop::bind(move || match props.variant.get() { ProfilerOverlayVariant::Tiles => TreemapVariant::Tiles, ProfilerOverlayVariant::Outline => TreemapVariant::Outline }))
                )
                .child(
                    toggle_button().label(copy::PO_HOLD()).size(Size::Small).on_change(move |v: &bool| cx.emit(ProfilerOverlayEvent::Hold(*v)))
                )
        })
    })
}
