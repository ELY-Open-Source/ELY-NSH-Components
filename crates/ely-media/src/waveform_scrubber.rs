//! 2010 WaveformScrubber: seeking by the sound itself: the waveform painted as it plays, a drag moving the playhead, with the time gone and the time left at its ends. (compose 91068e5b)

use ely_nsh_base::{CaptionVariant, StackVariant, WaveformVariant, caption, stack, waveform};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WaveformScrubber`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WaveformScrubberProps {
    /// The waveform, 0 to 1.
    #[prop(default)]
    pub peaks: Prop<Vec<f32>>,
    /// The playhead, in seconds.
    #[prop(default)]
    pub at: Prop<f32>,
    /// The length, in seconds.
    #[prop(default)]
    pub length: Prop<f32>,
    /// It plays.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// Paper or ink.
    #[prop(default)]
    pub variant: Prop<WaveformScrubberVariant>,
}

/// The looks of [`WaveformScrubber`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WaveformScrubberVariant {
    /// Paper.
    #[default]
    Paper,
    /// Ink.
    Ink,
}

/// What a [`WaveformScrubber`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WaveformScrubberEvent {
    /// The playhead was moved.
    #[args(seconds)]
    Seek(f32),
}

/// seeking by the sound itself: the waveform painted as it plays, a drag moving the playhead, with the time gone and the time left at its ends.
#[component]
pub fn WaveformScrubber(props: WaveformScrubberProps, cx: Scope<WaveformScrubberEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let head = signal(props.at.get_untracked());
            effect(move || head.set(props.at.get()));
            let stamp = |s: f32| SharedString::from(format!("{}:{:02}", s.max(0.0) as u32 / 60, s.max(0.0) as u32 % 60));
            stack().variant(StackVariant::Column)
                .child(
                    waveform().label(copy::WS_LABEL()).peaks(props.peaks).value(Prop::bind(move || head.get())).duration(props.length).playing(props.playing).labels(split(copy::WS_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { WaveformScrubberVariant::Paper => WaveformVariant::Paper, WaveformScrubberVariant::Ink => WaveformVariant::Ink }))
                        .on_seek(move |s: &f32| { head.set(*s); cx.emit(WaveformScrubberEvent::Seek(*s)) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            caption().variant(CaptionVariant::Note).text(Prop::bind(move || stamp(head.get())))
                        )
                        .child(
                            caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(format!("-{}", stamp(props.length.get() - head.get())))))
                        )
                )
        })
    })
}
