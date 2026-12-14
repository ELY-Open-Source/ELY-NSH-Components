//! 2177 PlaytestRecorder: recording a playtest: the game feed with a live tag, the recording time, a record key, a key to drop a marker, and the markers dropped so far. (compose d6285785)

use ely_nsh_base::{ButtonVariant, StackVariant, TimelineVariant, ToggleButtonVariant, VideoFrameVariant, button, stack, timeline, toggle_button, video_frame};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PlaytestRecorder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PlaytestRecorderProps {
    /// The game's video feed.
    #[prop(default)]
    pub feed: Prop<SharedString>,
    /// Who is playing.
    #[prop(default)]
    pub tester: Prop<SharedString>,
    /// The markers dropped.
    #[prop(default)]
    pub marks: Prop<Vec<SharedString>>,
    /// When each was dropped.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Monitor or bare feed.
    #[prop(default)]
    pub variant: Prop<PlaytestRecorderVariant>,
}

/// The looks of [`PlaytestRecorder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PlaytestRecorderVariant {
    /// A monitor.
    #[default]
    Monitor,
    /// Bare.
    Bare,
}

/// What a [`PlaytestRecorder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PlaytestRecorderEvent {
    /// Recording started or stopped.
    #[args(recording)]
    Record(bool),
    /// A marker was dropped.
    Mark,
}

/// recording a playtest: the game feed with a live tag, the recording time, a record key, a key to drop a marker, and the markers dropped so far.
#[component]
pub fn PlaytestRecorder(props: PlaytestRecorderProps, cx: Scope<PlaytestRecorderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let on = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    video_frame().src(props.feed).title(props.tester).live(Prop::bind(move || SharedString::from(if on.get() { copy::PR_REC() } else { SharedString::default() }))).paused(copy::PR_PAUSED()).play(copy::PR_PLAY()).pause(copy::PR_PAUSE())
                        .variant(Prop::bind(move || match props.variant.get() { PlaytestRecorderVariant::Monitor => VideoFrameVariant::Monitor, PlaytestRecorderVariant::Bare => VideoFrameVariant::Bare }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            toggle_button().label(copy::PR_RECORD()).variant(ToggleButtonVariant::Accent).pressed(Prop::bind(move || on.get())).on_change(move |v: &bool| { on.set(*v); cx.emit(PlaytestRecorderEvent::Record(*v)) })
                        )
                        .child(
                            button().label(copy::PR_MARK()).variant(ButtonVariant::Outline).disabled(Prop::bind(move || !on.get())).on_press(move || cx.emit(PlaytestRecorderEvent::Mark))
                        )
                )
                .child(
                    timeline().label(copy::PR_MARKS()).events(props.marks).times(props.times).now(copy::PR_NOW()).variant(TimelineVariant::Rail)
                )
        })
    })
}
