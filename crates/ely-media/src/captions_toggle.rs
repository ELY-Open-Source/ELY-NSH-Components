//! 1983 CaptionsToggle: captions on a video: a CC key that turns them on or off, the track picker, and the cue at the playhead on an ink plate. (compose 91068e5b)

use ely_nsh_base::{Size, StackVariant, SubtitleTrackVariant, ToggleButtonVariant, stack, subtitle_track, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CaptionsToggle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CaptionsToggleProps {
    /// The caption tracks.
    #[prop(default)]
    pub tracks: Prop<Vec<SharedString>>,
    /// The chosen track's cues.
    #[prop(default)]
    pub cues: Prop<Vec<SharedString>>,
    /// Each cue's start, in seconds.
    #[prop(default)]
    pub times: Prop<Vec<f64>>,
    /// The playhead, in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// An overlay or a transcript.
    #[prop(default)]
    pub variant: Prop<CaptionsToggleVariant>,
}

/// The looks of [`CaptionsToggle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CaptionsToggleVariant {
    /// An overlay.
    #[default]
    Overlay,
    /// A transcript.
    Transcript,
}

/// What a [`CaptionsToggle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CaptionsToggleEvent {
    /// The track changed: 0 off.
    #[args(track)]
    Change(u32),
}

/// captions on a video: a CC key that turns them on or off, the track picker, and the cue at the playhead on an ink plate.
#[component]
pub fn CaptionsToggle(props: CaptionsToggleProps, cx: Scope<CaptionsToggleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let track = signal(0u32);
            let last = signal(1u32);
            let pick = move |i: u32| { if i > 0 { last.set(i) } track.set(i); cx.emit(CaptionsToggleEvent::Change(i)) };
            stack().variant(StackVariant::Column)
                .child(
                    toggle_button().label(copy::CT_CC()).pressed(Prop::bind(move || track.get() > 0)).variant(ToggleButtonVariant::Ink).size(Size::Small)
                        .on_change(move |v: &bool| pick(if *v { last.get_untracked() } else { 0 }))
                )
                .child(
                    subtitle_track().label(copy::CT_LABEL()).off(copy::CT_OFF()).tracks(props.tracks).cues(props.cues).times(props.times).at(props.at).value(Prop::bind(move || track.get()))
                        .variant(Prop::bind(move || match props.variant.get() { CaptionsToggleVariant::Overlay => SubtitleTrackVariant::Overlay, CaptionsToggleVariant::Transcript => SubtitleTrackVariant::Transcript }))
                        .on_select(move |i: &u32| pick(*i))
                )
        })
    })
}
