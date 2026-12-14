//! 1293 ChannelStrip: one channel top to bottom: input gain and pan knobs, mute and solo keys, the fader beside its peak meter, and the channel name. (compose 39f40aa2)

use ely_nsh_base::{FaderVariant, PeakMeterVariant, SilkscreenLabelVariant, Size, StackVariant, ToggleButtonVariant, fader, knob, peak_meter, silkscreen_label, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChannelStrip`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChannelStripProps {
    /// The channel name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The input gain in dB, -24 to 24.
    #[prop(default)]
    pub gain: Prop<f32>,
    /// The pan, -1 left to 1 right.
    #[prop(default)]
    pub pan: Prop<f32>,
    /// The fader level in dB, -60 to 6.
    #[prop(default)]
    pub level: Prop<f32>,
    /// The peak in dBFS, -60 to 0.
    #[prop(default)]
    pub peak: Prop<f32>,
    /// Outline or accent fader.
    #[prop(default)]
    pub variant: Prop<ChannelStripVariant>,
}

/// The looks of [`ChannelStrip`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChannelStripVariant {
    /// An outlined fader.
    #[default]
    Outline,
    /// An accent fader.
    Accent,
}

/// What a [`ChannelStrip`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChannelStripEvent {
    /// The gain moved.
    #[args(db)]
    Gain(f32),
    /// The pan moved.
    #[args(pan)]
    Pan(f32),
    /// The fader moved.
    #[args(db)]
    Level(f32),
    /// Mute was pressed.
    #[args(on)]
    Mute(bool),
    /// Solo was pressed.
    #[args(on)]
    Solo(bool),
}

/// one channel top to bottom: input gain and pan knobs, mute and solo keys, the fader beside its peak meter, and the channel name.
#[component]
pub fn ChannelStrip(props: ChannelStripProps, cx: Scope<ChannelStripEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    knob().label(copy::CS_GAIN()).value(props.gain).min(-24.0).max(24.0).step(0.5).size(Size::Small).on_change(move |v: &f32| cx.emit(ChannelStripEvent::Gain(*v)))
                )
                .child(
                    knob().label(copy::CS_PAN()).value(props.pan).min(-1.0).max(1.0).step(0.01).size(Size::Small).on_change(move |v: &f32| cx.emit(ChannelStripEvent::Pan(*v)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            toggle_button().label(copy::CS_MUTE()).variant(ToggleButtonVariant::Ink).size(Size::Small).on_change(move |v: &bool| cx.emit(ChannelStripEvent::Mute(*v)))
                        )
                        .child(
                            toggle_button().label(copy::CS_SOLO()).variant(ToggleButtonVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(ChannelStripEvent::Solo(*v)))
                        )
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            fader().label(copy::CS_LEVEL()).value(props.level).min(-60.0).max(6.0).step(0.5).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { ChannelStripVariant::Outline => FaderVariant::Outline, ChannelStripVariant::Accent => FaderVariant::Accent }))
                                .on_change(move |v: &f32| cx.emit(ChannelStripEvent::Level(*v)))
                        )
                        .child(
                            peak_meter().label(copy::CS_PEAK()).channels(Prop::bind(move || vec![props.name.get()])).values(Prop::bind(move || vec![props.peak.get()])).labels(split(copy::CS_PEAK_WORDS())).variant(PeakMeterVariant::Mono).size(Size::Small)
                        )
                )
                .child(
                    silkscreen_label().text(props.name).variant(SilkscreenLabelVariant::Boxed).size(Size::Small)
                )
        })
    })
}
