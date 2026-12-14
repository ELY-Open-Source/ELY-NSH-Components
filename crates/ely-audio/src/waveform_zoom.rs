//! 1337 WaveformZoom: a waveform to zoom into: the zoom steps, the wave at that zoom with its playhead, and the zoom and position as words. (compose 39f40aa2)

use ely_nsh_base::{Size, StackVariant, TextVariant, WaveformVariant, segmented_control, stack, text, waveform};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WaveformZoom`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WaveformZoomProps {
    /// The peaks, 0 to 1.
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
    pub variant: Prop<WaveformZoomVariant>,
}

/// The looks of [`WaveformZoom`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WaveformZoomVariant {
    /// A paper wave.
    #[default]
    Paper,
    /// An ink wave.
    Ink,
}

/// What a [`WaveformZoom`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WaveformZoomEvent {
    /// The zoom changed: 1, 2, 4 or 8.
    #[args(zoom)]
    Zoom(u32),
    /// The playhead moved.
    #[args(seconds)]
    Seek(f32),
}

/// a waveform to zoom into: the zoom steps, the wave at that zoom with its playhead, and the zoom and position as words.
#[component]
pub fn WaveformZoom(props: WaveformZoomProps, cx: Scope<WaveformZoomEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let zoom = signal(1u32);
            let head = signal(props.at.get_untracked());
            effect(move || head.set(props.at.get()));
            let words = move || SharedString::from(copy::WZ_STATUS().replace("{zoom}", &zoom.get().to_string()).replace("{time}", &format!("{:.2}", head.get())));
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::WZ_ZOOM()).items(split(copy::WZ_STEPS())).value(Prop::bind(move || zoom.get().trailing_zeros())).size(Size::Small)
                        .on_change(move |i: &u32| { zoom.set(1 << *i); cx.emit(WaveformZoomEvent::Zoom(1 << *i)) })
                )
                .child(
                    waveform().label(copy::WZ_WAVE()).peaks(props.peaks).value(Prop::bind(move || head.get())).duration(props.duration).labels(split(copy::WZ_WORDS())).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { WaveformZoomVariant::Paper => WaveformVariant::Paper, WaveformZoomVariant::Ink => WaveformVariant::Ink }))
                        .on_seek(move |s: &f32| { head.set(*s); cx.emit(WaveformZoomEvent::Seek(*s)) })
                        .on_zoom(move |z: &u32| { zoom.set(*z); cx.emit(WaveformZoomEvent::Zoom(*z)) })
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(words))
                )
        })
    })
}
