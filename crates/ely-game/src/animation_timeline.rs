//! 2169 AnimationTimeline: a clip's tracks on a frame scale: each track's keyed span as a bar, the playhead as a rule, and transport keys to play the clip. (compose d6285785)

use ely_nsh_base::{GanttChartVariant, Size, StackVariant, TransportKeyVariant, gantt_chart, stack, transport_key};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AnimationTimeline`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AnimationTimelineProps {
    /// The animated tracks.
    #[prop(default)]
    pub tracks: Prop<Vec<SharedString>>,
    /// Each track's first keyed frame, from 1.
    #[prop(default)]
    pub starts: Prop<Vec<u32>>,
    /// How many frames each spans.
    #[prop(default)]
    pub lengths: Prop<Vec<u32>>,
    /// The frame the playhead stands on.
    #[prop(default)]
    pub playhead: Prop<u32>,
    /// Whether it plays.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// Bars or ruled lanes.
    #[prop(default)]
    pub variant: Prop<AnimationTimelineVariant>,
}

/// The looks of [`AnimationTimeline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AnimationTimelineVariant {
    /// Bars.
    #[default]
    Bars,
    /// Ruled lanes.
    Ruled,
}

/// What a [`AnimationTimeline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AnimationTimelineEvent {
    /// A track was picked.
    #[args(track)]
    Track(u32),
    /// Play or stop was pressed.
    #[args(playing)]
    Play(bool),
}

/// a clip's tracks on a frame scale: each track's keyed span as a bar, the playhead as a rule, and transport keys to play the clip.
#[component]
pub fn AnimationTimeline(props: AnimationTimelineProps, cx: Scope<AnimationTimelineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    transport_key().labels(split(copy::AT_KEYS())).playing(props.playing).size(Size::Small).variant(TransportKeyVariant::Strip)
                        .on_play(move || cx.emit(AnimationTimelineEvent::Play(true))).on_stop(move || cx.emit(AnimationTimelineEvent::Play(false)))
                )
                .child(
                    gantt_chart().label(copy::AT_TITLE()).tasks(props.tracks).starts(props.starts).durations(props.lengths).today(props.playhead).marks(split(copy::AT_MARKS())).bar(copy::AT_BAR())
                        .variant(Prop::bind(move || match props.variant.get() { AnimationTimelineVariant::Bars => GanttChartVariant::Bars, AnimationTimelineVariant::Ruled => GanttChartVariant::Ruled }))
                        .on_select(move |i: &u32| cx.emit(AnimationTimelineEvent::Track(*i)))
                )
        })
    })
}
