//! 1387 VideoTimeline: the edit's timeline: the playhead timecode and zoom keys, a rail to move the playhead, and the clips as blocks on their tracks. (compose dd463052)

use ely_nsh_base::{MonoReadoutVariant, ScrubberVariant, Size, SongArrangerVariant, StackVariant, mono_readout, scrubber, segmented_control, song_arranger, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VideoTimeline`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VideoTimelineProps {
    /// The track names, top to bottom.
    #[prop(default)]
    pub tracks: Prop<Vec<SharedString>>,
    /// The clip names; a block's color follows its clip.
    #[prop(default)]
    pub clips: Prop<Vec<SharedString>>,
    /// The blocks as flat quads: clip, track, first second from 0, length in seconds.
    #[prop(default)]
    pub blocks: Prop<Vec<u32>>,
    /// The playhead in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// The edit's length in seconds.
    #[prop(default)]
    pub duration: Prop<f64>,
    /// Paper or ink lanes.
    #[prop(default)]
    pub variant: Prop<VideoTimelineVariant>,
}

/// The looks of [`VideoTimeline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VideoTimelineVariant {
    /// Paper lanes.
    #[default]
    Paper,
    /// Ink lanes.
    Ink,
}

/// What a [`VideoTimeline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VideoTimelineEvent {
    /// The playhead moved.
    #[args(seconds)]
    Seek(f64),
    /// A block was chosen.
    #[args(block)]
    Select(u32),
    /// The zoom changed, 0 the whole edit.
    #[args(step)]
    Zoom(u32),
}

/// the edit's timeline: the playhead timecode and zoom keys, a rail to move the playhead, and the clips as blocks on their tracks.
#[component]
pub fn VideoTimeline(props: VideoTimelineProps, cx: Scope<VideoTimelineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let head = signal(props.at.get_untracked());
            effect(move || head.set(props.at.get()));
            let tc = |t: f64| { let f = (t * 24.0).round() as u64; format!("{:02}:{:02}:{:02}:{:02}", f / 86400, f / 1440 % 60, f / 24 % 60, f % 24) };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::VT_TIMECODE()).value(Prop::bind(move || SharedString::from(tc(head.get())))).places(11).variant(MonoReadoutVariant::Lcd).size(Size::Small)
                        )
                        .child(
                            segmented_control().label(copy::VT_ZOOM()).items(split(copy::VT_ZOOMS())).size(Size::Small).on_change(move |i: &u32| cx.emit(VideoTimelineEvent::Zoom(*i)))
                        )
                )
                .child(
                    scrubber().label(copy::VT_RULER()).value(Prop::bind(move || head.get())).duration(props.duration).buffered(props.duration).buffer_label(copy::VT_LOADED()).variant(ScrubberVariant::Rail).on_seek(move |s: &f64| { head.set(*s); cx.emit(VideoTimelineEvent::Seek(*s)) })
                )
                .child(
                    song_arranger().label(copy::VT_TRACKS()).sections(props.clips).tracks(props.tracks).values(props.blocks).labels(split(copy::VT_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { VideoTimelineVariant::Paper => SongArrangerVariant::Paper, VideoTimelineVariant::Ink => SongArrangerVariant::Ink }))
                        .on_select(move |i: &u32| cx.emit(VideoTimelineEvent::Select(*i)))
                )
        })
    })
}
