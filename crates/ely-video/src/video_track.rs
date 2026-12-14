//! 1388 VideoTrack: one picture track: its name with lock and hide chips, and its clips as bars along the seconds with the playhead rule. (compose dd463052)

use ely_nsh_base::{GanttChartVariant, SilkscreenLabelVariant, Size, StackVariant, ToggleChipVariant, gantt_chart, silkscreen_label, stack, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VideoTrack`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VideoTrackProps {
    /// The track name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The clip names, in order.
    #[prop(default)]
    pub clips: Prop<Vec<SharedString>>,
    /// Each clip's first second, from 1.
    #[prop(default)]
    pub starts: Prop<Vec<u32>>,
    /// Each clip's length in seconds.
    #[prop(default)]
    pub lengths: Prop<Vec<u32>>,
    /// The playhead second; 0 draws none.
    #[prop(default)]
    pub at: Prop<u32>,
    /// Bars or ruled lane.
    #[prop(default)]
    pub variant: Prop<VideoTrackVariant>,
}

/// The looks of [`VideoTrack`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VideoTrackVariant {
    /// Plain bars.
    #[default]
    Bars,
    /// A ruled lane.
    Ruled,
}

/// What a [`VideoTrack`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VideoTrackEvent {
    /// A clip was chosen.
    #[args(clip)]
    Select(u32),
    /// The track was locked or freed.
    #[args(on)]
    Lock(bool),
    /// The track was hidden or shown.
    #[args(on)]
    Hide(bool),
}

/// one picture track: its name with lock and hide chips, and its clips as bars along the seconds with the playhead rule.
#[component]
pub fn VideoTrack(props: VideoTrackProps, cx: Scope<VideoTrackEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            silkscreen_label().text(props.name).variant(SilkscreenLabelVariant::Boxed).size(Size::Small)
                        )
                        .child(
                            toggle_chip().label(copy::VK_LOCK()).variant(ToggleChipVariant::Ink).size(Size::Small).on_change(move |v: &bool| cx.emit(VideoTrackEvent::Lock(*v)))
                        )
                        .child(
                            toggle_chip().label(copy::VK_HIDE()).variant(ToggleChipVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(VideoTrackEvent::Hide(*v)))
                        )
                )
                .child(
                    gantt_chart().label(props.name).tasks(props.clips).starts(props.starts).durations(props.lengths).today(props.at).marks(split(copy::VK_MARKS())).bar(copy::VK_BAR())
                        .variant(Prop::bind(move || match props.variant.get() { VideoTrackVariant::Bars => GanttChartVariant::Bars, VideoTrackVariant::Ruled => GanttChartVariant::Ruled }))
                        .on_select(move |i: &u32| cx.emit(VideoTrackEvent::Select(*i)))
                )
        })
    })
}
