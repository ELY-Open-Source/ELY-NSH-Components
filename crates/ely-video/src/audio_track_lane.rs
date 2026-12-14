//! 1389 AudioTrackLane: one sound track under the picture: its name, mute and clip lamp, the wave with the playhead, and a meter. (compose dd463052)

use ely_nsh_base::{LedIndicatorVariant, PeakMeterVariant, RockerSwitchVariant, SilkscreenLabelVariant, Size, StackVariant, WaveformVariant, led_indicator, peak_meter, rocker_switch, silkscreen_label, stack, waveform};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AudioTrackLane`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AudioTrackLaneProps {
    /// The track name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The sound's peaks, 0 to 1.
    #[prop(default)]
    pub peaks: Prop<Vec<f32>>,
    /// The playhead in seconds.
    #[prop(default)]
    pub at: Prop<f32>,
    /// The length in seconds.
    #[prop(default)]
    pub duration: Prop<f32>,
    /// The level now in dBFS, -60 to 0.
    #[prop(default)]
    pub level: Prop<f32>,
    /// Paper or ink wave.
    #[prop(default)]
    pub variant: Prop<AudioTrackLaneVariant>,
}

/// The looks of [`AudioTrackLane`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AudioTrackLaneVariant {
    /// A paper wave.
    #[default]
    Paper,
    /// An ink wave.
    Ink,
}

/// What a [`AudioTrackLane`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AudioTrackLaneEvent {
    /// The track was muted or let through.
    #[args(on)]
    Mute(bool),
    /// The playhead moved.
    #[args(seconds)]
    Seek(f32),
}

/// one sound track under the picture: its name, mute and clip lamp, the wave with the playhead, and a meter.
#[component]
pub fn AudioTrackLane(props: AudioTrackLaneProps, cx: Scope<AudioTrackLaneEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            silkscreen_label().text(props.name).variant(SilkscreenLabelVariant::Arrow).size(Size::Small)
                        )
                        .child(
                            rocker_switch().label(copy::AT_MUTE()).on(copy::AT_MUTED()).off(copy::AT_OPEN()).variant(RockerSwitchVariant::Ink).size(Size::Small).on_change(move |v: &bool| cx.emit(AudioTrackLaneEvent::Mute(*v)))
                        )
                        .child(
                            led_indicator().label(copy::AT_CLIP()).lit(Prop::bind(move || props.level.get() > -1.0)).on(copy::AT_CLIPPING()).off(copy::AT_CLEAN()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                        )
                )
                .child(
                    waveform().label(props.name).peaks(props.peaks).value(props.at).duration(props.duration).labels(split(copy::AT_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { AudioTrackLaneVariant::Paper => WaveformVariant::Paper, AudioTrackLaneVariant::Ink => WaveformVariant::Ink }))
                        .on_seek(move |s: &f32| cx.emit(AudioTrackLaneEvent::Seek(*s)))
                )
                .child(
                    peak_meter().label(copy::AT_LEVEL()).channels(Prop::bind(move || vec![props.name.get()])).values(Prop::bind(move || vec![props.level.get()])).labels(split(copy::AT_METER_WORDS())).variant(PeakMeterVariant::Mono).size(Size::Small)
                )
        })
    })
}
