//! 0845 TelehealthRoom: a video visit: the clinician and patient tiles with who is speaking and who is muted, the call keys docked under them, and the elapsed time. (compose 7c58d73b)

use ely_nsh_base::{CallControlsVariant, RelativeTimeVariant, StackVariant, VideoGridVariant, call_controls, relative_time, stack, video_grid};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TelehealthRoom`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TelehealthRoomProps {
    /// The people in the call.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each one's video.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// Who is speaking now.
    #[prop(default)]
    pub speaker: Prop<u32>,
    /// When the call began, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub started: Prop<f64>,
    /// Grid or spotlight.
    #[prop(default)]
    pub variant: Prop<TelehealthRoomVariant>,
}

/// The looks of [`TelehealthRoom`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TelehealthRoomVariant {
    /// The speaker large.
    #[default]
    Spotlight,
    /// Equal tiles.
    Grid,
}

/// What a [`TelehealthRoom`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TelehealthRoomEvent {
    /// The microphone was muted or unmuted.
    #[args(muted)]
    Mute(bool),
    /// The camera was turned off or on.
    #[args(off)]
    Camera(bool),
    /// The call was ended.
    End,
}

/// a video visit: the clinician and patient tiles with who is speaking and who is muted, the call keys docked under them, and the elapsed time.
#[component]
pub fn TelehealthRoom(props: TelehealthRoomProps, cx: Scope<TelehealthRoomEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let muted = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    relative_time().time(props.started).label(copy::TR_ELAPSED()).units(split(copy::TR_UNITS())).variant(RelativeTimeVariant::Inline)
                )
                .child(
                    video_grid().label(copy::TR_LABEL()).names(props.names).sources(props.sources).speaker(props.speaker).labels(split(copy::TR_TILES())).max(4)
                        .muted(Prop::bind(move || if muted.get() { vec![props.names.with(|n| n.len().saturating_sub(1) as u32)] } else { Vec::new() }))
                        .variant(Prop::bind(move || match props.variant.get() { TelehealthRoomVariant::Spotlight => VideoGridVariant::Spotlight, TelehealthRoomVariant::Grid => VideoGridVariant::Grid }))
                )
                .child(
                    call_controls().label(copy::TR_CONTROLS()).labels(split(copy::TR_KEYS())).variant(CallControlsVariant::Dock)
                        .on_mute(move |b: &bool| { muted.set(*b); cx.emit(TelehealthRoomEvent::Mute(*b)) })
                        .on_camera(move |b: &bool| cx.emit(TelehealthRoomEvent::Camera(*b)))
                        .on_end(move || cx.emit(TelehealthRoomEvent::End))
                )
        })
    })
}
