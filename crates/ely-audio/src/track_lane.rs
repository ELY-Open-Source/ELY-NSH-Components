//! 1275 TrackLane: one track's lane: its name, the audio drawn as a waveform with a playhead, and the clip's time readout. (compose 39f40aa2)

use ely_nsh_base::{SilkscreenLabelVariant, Size, StackVariant, WaveformEvent, WaveformVariant, silkscreen_label, stack, waveform};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrackLane`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrackLaneProps {
    /// The track name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The audio's peaks, 0 to 1.
    #[prop(default)]
    pub peaks: Prop<Vec<f32>>,
    /// The length in seconds.
    #[prop(default)]
    pub duration: Prop<f32>,
    /// The playhead in seconds.
    #[prop(default)]
    pub at: Prop<f32>,
    /// Paper or ink wave.
    #[prop(default)]
    pub variant: Prop<TrackLaneVariant>,
}

/// The looks of [`TrackLane`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrackLaneVariant {
    /// A paper wave.
    #[default]
    Paper,
    /// An ink wave.
    Ink,
}

/// What a [`TrackLane`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TrackLaneEvent {
    /// The playhead moved.
    #[args(seconds)]
    Seek(f32),
    /// A region was chosen, in seconds.
    #[args(start, end)]
    Select(f32, f32),
}

/// one track's lane: its name, the audio drawn as a waveform with a playhead, and the clip's time readout.
#[component]
pub fn TrackLane(props: TrackLaneProps, cx: Scope<TrackLaneEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    silkscreen_label().text(props.name).variant(SilkscreenLabelVariant::Rule).size(Size::Small)
                )
                .child(
                    waveform().label(props.name).peaks(props.peaks).value(props.at).duration(props.duration).labels(split(copy::TL_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { TrackLaneVariant::Paper => WaveformVariant::Paper, TrackLaneVariant::Ink => WaveformVariant::Ink }))
                        .on_seek(move |s: &f32| cx.emit(TrackLaneEvent::Seek(*s)))
                        .on_select(move |e: &WaveformEvent| if let WaveformEvent::Select(a, b) = e { cx.emit(TrackLaneEvent::Select(*a, *b)) })
                )
        })
    })
}
