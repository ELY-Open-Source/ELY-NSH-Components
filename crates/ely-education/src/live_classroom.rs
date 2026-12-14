//! 0950 LiveClassroom: a class in session: the teacher and students as video tiles, who is here on a roster, a key to raise a hand, and the call keys to mute, share or leave. (compose 0ca0a536)

use ely_nsh_base::{CallControlsVariant, HeadingVariant, PresenceAvatarsVariant, Size, StackVariant, ToggleButtonVariant, VideoGridVariant, call_controls, heading, presence_avatars, stack, toggle_button, video_grid};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LiveClassroom`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LiveClassroomProps {
    /// The class.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Who is in it, the teacher first.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each person's video; empty shows their avatar.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// Each person's status: 0 here, 1 away, 2 busy, 3 dropped.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// Who is speaking.
    #[prop(default)]
    pub speaker: Prop<u32>,
    /// Spotlight or grid.
    #[prop(default)]
    pub variant: Prop<LiveClassroomVariant>,
}

/// The looks of [`LiveClassroom`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LiveClassroomVariant {
    /// The speaker large.
    #[default]
    Spotlight,
    /// Even tiles.
    Grid,
}

/// What a [`LiveClassroom`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LiveClassroomEvent {
    /// A hand was raised or lowered.
    #[args(raised)]
    Hand(bool),
    /// The microphone was muted or unmuted.
    #[args(muted)]
    Mute(bool),
    /// Leaving was asked for.
    Leave,
}

/// a class in session: the teacher and students as video tiles, who is here on a roster, a key to raise a hand, and the call keys to mute, share or leave.
#[component]
pub fn LiveClassroom(props: LiveClassroomProps, cx: Scope<LiveClassroomEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let raised = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.title).variant(HeadingVariant::Section)
                        )
                        .child(
                            toggle_button().label(copy::LC_HAND()).pressed(Prop::bind(move || raised.get())).variant(ToggleButtonVariant::Accent).size(Size::Small)
                                .on_change(move |v: &bool| { raised.set(*v); cx.emit(LiveClassroomEvent::Hand(*v)) })
                        )
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            video_grid().label(copy::LC_LABEL()).names(props.names).sources(props.sources).speaker(props.speaker).labels(split(copy::LC_TILES())).max(6)
                                .variant(Prop::bind(move || match props.variant.get() { LiveClassroomVariant::Spotlight => VideoGridVariant::Spotlight, LiveClassroomVariant::Grid => VideoGridVariant::Grid }))
                        )
                        .child(
                            presence_avatars().label(copy::LC_ROSTER()).names(props.names).statuses(props.statuses).labels(split(copy::LC_STATUSES())).max(8).variant(PresenceAvatarsVariant::Roster).size(Size::Small)
                        )
                )
                .child(
                    call_controls().label(copy::LC_CONTROLS()).labels(split(copy::LC_KEYS())).variant(CallControlsVariant::Floating)
                        .on_mute(move |b: &bool| cx.emit(LiveClassroomEvent::Mute(*b)))
                        .on_end(move || cx.emit(LiveClassroomEvent::Leave))
                )
        })
    })
}
