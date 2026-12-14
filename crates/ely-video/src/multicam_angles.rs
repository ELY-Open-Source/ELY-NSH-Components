//! 1404 MulticamAngles: the camera angles playing side by side with the live angle marked, and keys to cut to an angle. (compose dd463052)

use ely_nsh_base::{SegmentedControlVariant, Size, StackVariant, VideoGridVariant, segmented_control, stack, video_grid};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MulticamAngles`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MulticamAnglesProps {
    /// The angle names.
    #[prop(default)]
    pub angles: Prop<Vec<SharedString>>,
    /// Each angle's video.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// The angle in the cut now.
    #[prop(default)]
    pub live: Prop<u32>,
    /// A grid or spotlight.
    #[prop(default)]
    pub variant: Prop<MulticamAnglesVariant>,
}

/// The looks of [`MulticamAngles`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MulticamAnglesVariant {
    /// A grid.
    #[default]
    Grid,
    /// The live angle large.
    Spotlight,
}

/// What a [`MulticamAngles`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MulticamAnglesEvent {
    /// The edit cut to an angle.
    #[args(angle)]
    Cut(u32),
}

/// the camera angles playing side by side with the live angle marked, and keys to cut to an angle.
#[component]
pub fn MulticamAngles(props: MulticamAnglesProps, cx: Scope<MulticamAnglesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let live = signal(props.live.get_untracked());
            effect(move || live.set(props.live.get()));
            stack().variant(StackVariant::Column)
                .child(
                    video_grid().label(copy::MA_GRID()).names(props.angles).sources(props.sources).speaker(Prop::bind(move || live.get())).labels(split(copy::MA_WORDS())).max(9)
                        .variant(Prop::bind(move || match props.variant.get() { MulticamAnglesVariant::Grid => VideoGridVariant::Grid, MulticamAnglesVariant::Spotlight => VideoGridVariant::Spotlight }))
                )
                .child(
                    segmented_control().label(copy::MA_CUT()).items(props.angles).value(Prop::bind(move || live.get())).variant(SegmentedControlVariant::Solid).size(Size::Small)
                        .on_change(move |i: &u32| { live.set(*i); cx.emit(MulticamAnglesEvent::Cut(*i)) })
                )
        })
    })
}
