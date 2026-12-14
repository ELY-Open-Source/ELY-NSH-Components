//! 2441 CctvWall: the camera wall: the layout of 4, 9 or 16 tiles, and the camera feeds in a grid with one pinned large. (compose 13cd6e1b)

use ely_nsh_base::{Size, StackVariant, VideoGridEvent, VideoGridVariant, segmented_control, stack, video_grid};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CctvWall`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CctvWallProps {
    /// The camera names.
    #[prop(default)]
    pub cameras: Prop<Vec<SharedString>>,
    /// Each camera's stream.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// The camera marked as active.
    #[prop(default)]
    pub focus: Prop<u32>,
    /// A grid or a spotlight.
    #[prop(default)]
    pub variant: Prop<CctvWallVariant>,
}

/// The looks of [`CctvWall`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CctvWallVariant {
    /// A grid.
    #[default]
    Grid,
    /// A spotlight.
    Spotlight,
}

/// What a [`CctvWall`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CctvWallEvent {
    /// A camera was pinned or unpinned.
    #[args(camera, pinned)]
    Pin(u32, bool),
}

/// the camera wall: the layout of 4, 9 or 16 tiles, and the camera feeds in a grid with one pinned large.
#[component]
pub fn CctvWall(props: CctvWallProps, cx: Scope<CctvWallEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let layout = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::CC_LAYOUT()).items(split(copy::CC_LAYOUTS())).value(Prop::bind(move || layout.get())).size(Size::Small).on_change(move |i: &u32| layout.set(*i))
                )
                .child(
                    video_grid().label(copy::CC_WALL()).names(props.cameras).sources(props.sources).speaker(props.focus).labels(split(copy::CC_WORDS())).max(Prop::bind(move || [4u32, 9, 16][layout.get().min(2) as usize]))
                        .variant(Prop::bind(move || match props.variant.get() { CctvWallVariant::Grid => VideoGridVariant::Grid, CctvWallVariant::Spotlight => VideoGridVariant::Spotlight }))
                        .on_pin(move |e: &VideoGridEvent| { let VideoGridEvent::Pin(i, b) = e; cx.emit(CctvWallEvent::Pin(*i, *b)) })
                )
        })
    })
}
