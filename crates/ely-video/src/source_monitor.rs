//! 1399 SourceMonitor: the source clip before it goes in: the picture with its timecode, a rail with the in and out, and keys to insert or overwrite. (compose dd463052)

use ely_nsh_base::{ButtonGroupVariant, ScrubberVariant, Size, StackVariant, VideoFrameVariant, button_group, scrubber, stack, video_frame};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SourceMonitor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SourceMonitorProps {
    /// The clip file.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The clip name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The clip length in seconds.
    #[prop(default)]
    pub duration: Prop<f64>,
    /// The in and out points in seconds.
    #[prop(default)]
    pub points: Prop<Vec<f64>>,
    /// A monitor or bare picture.
    #[prop(default)]
    pub variant: Prop<SourceMonitorVariant>,
}

/// The looks of [`SourceMonitor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SourceMonitorVariant {
    /// A monitor.
    #[default]
    Monitor,
    /// A bare picture.
    Bare,
}

/// What a [`SourceMonitor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SourceMonitorEvent {
    /// The playhead moved.
    #[args(seconds)]
    Seek(f64),
    /// A key was pressed: 0 insert, 1 overwrite.
    #[args(kind)]
    Edit(u32),
}

/// the source clip before it goes in: the picture with its timecode, a rail with the in and out, and keys to insert or overwrite.
#[component]
pub fn SourceMonitor(props: SourceMonitorProps, cx: Scope<SourceMonitorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    video_frame().src(props.src).title(props.name).timecode(copy::SM_TIMECODE()).live(copy::SM_LIVE()).paused(copy::SM_PAUSED()).play(copy::SM_PLAY()).pause(copy::SM_PAUSE())
                        .variant(Prop::bind(move || match props.variant.get() { SourceMonitorVariant::Monitor => VideoFrameVariant::Monitor, SourceMonitorVariant::Bare => VideoFrameVariant::Bare }))
                )
                .child(
                    scrubber().label(copy::SM_RAIL()).duration(props.duration).marks(props.points).buffer_label(copy::SM_LOADED()).variant(ScrubberVariant::Chapters).on_seek(move |s: &f64| cx.emit(SourceMonitorEvent::Seek(*s)))
                )
                .child(
                    button_group().label(copy::SM_EDITS()).items(split(copy::SM_KEYS())).variant(ButtonGroupVariant::Primary).size(Size::Small).on_press(move |k: &u32| cx.emit(SourceMonitorEvent::Edit(*k)))
                )
        })
    })
}
