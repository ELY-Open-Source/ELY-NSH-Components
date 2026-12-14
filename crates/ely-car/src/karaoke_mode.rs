//! 1664 KaraokeMode: karaoke: the lyric at the playhead, the microphone levels, and the echo to dial in. (compose eaaaed5c)

use ely_nsh_base::{Size, StackVariant, SubtitleTrackVariant, knob, peak_meter, stack, subtitle_track};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`KaraokeMode`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct KaraokeModeProps {
    /// The lyric lines.
    #[prop(default)]
    pub lyrics: Prop<Vec<SharedString>>,
    /// Each line's start, in seconds.
    #[prop(default)]
    pub times: Prop<Vec<f64>>,
    /// The playhead, in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// Each microphone's level in dBFS.
    #[prop(default)]
    pub mics: Prop<Vec<f32>>,
    /// The echo, 0 to 1.
    #[prop(default)]
    pub echo: Prop<f32>,
    /// An overlay or transcript.
    #[prop(default)]
    pub variant: Prop<KaraokeModeVariant>,
}

/// The looks of [`KaraokeMode`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum KaraokeModeVariant {
    /// An overlay.
    #[default]
    Overlay,
    /// A transcript.
    Transcript,
}

/// What a [`KaraokeMode`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KaraokeModeEvent {
    /// The echo was turned.
    #[args(amount)]
    Echo(f32),
}

/// karaoke: the lyric at the playhead, the microphone levels, and the echo to dial in.
#[component]
pub fn KaraokeMode(props: KaraokeModeProps, cx: Scope<KaraokeModeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    subtitle_track().label(copy::KM_LABEL()).off(copy::KM_OFF()).tracks(split(copy::KM_TRACK())).cues(props.lyrics).times(props.times).at(props.at).value(1)
                        .variant(Prop::bind(move || match props.variant.get() { KaraokeModeVariant::Overlay => SubtitleTrackVariant::Overlay, KaraokeModeVariant::Transcript => SubtitleTrackVariant::Transcript }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            peak_meter().label(copy::KM_MICS()).channels(split(copy::KM_CHANNELS())).values(props.mics).labels(split(copy::KM_WORDS())).size(Size::Small)
                        )
                        .child(
                            knob().label(copy::KM_ECHO()).value(props.echo).min(0.0).max(1.0).step(0.05).on_change(move |v: &f32| cx.emit(KaraokeModeEvent::Echo(*v)))
                        )
                )
        })
    })
}
