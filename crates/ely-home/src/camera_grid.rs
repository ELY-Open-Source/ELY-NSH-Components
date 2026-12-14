//! 1540 CameraGrid: all cameras in one grid, the one that saw motion last lit, any of them pinned large. (compose 7fde77d6)

use ely_nsh_base::{HeadingVariant, StackVariant, VideoGridEvent, VideoGridVariant, heading, stack, video_grid};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CameraGrid`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CameraGridProps {
    /// The cameras.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each camera's stream or file.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// The camera that saw motion last.
    #[prop(default)]
    pub active: Prop<u32>,
    /// A grid or spotlight.
    #[prop(default)]
    pub variant: Prop<CameraGridVariant>,
}

/// The looks of [`CameraGrid`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CameraGridVariant {
    /// A grid.
    #[default]
    Grid,
    /// A spotlight.
    Spotlight,
}

/// What a [`CameraGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CameraGridEvent {
    /// A camera was pinned.
    #[args(index)]
    Pin(u32),
}

/// all cameras in one grid, the one that saw motion last lit, any of them pinned large.
#[component]
pub fn CameraGrid(props: CameraGridProps, cx: Scope<CameraGridEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::CG_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    video_grid().label(copy::CG_TITLE()).names(props.names).sources(props.sources).speaker(props.active).labels(split(copy::CG_WORDS())).max(6)
                        .variant(Prop::bind(move || match props.variant.get() { CameraGridVariant::Grid => VideoGridVariant::Grid, CameraGridVariant::Spotlight => VideoGridVariant::Spotlight }))
                        .on_pin(move |e: &VideoGridEvent| { let VideoGridEvent::Pin(i, on) = e; if *on { cx.emit(CameraGridEvent::Pin(*i)) } })
                )
        })
    })
}
