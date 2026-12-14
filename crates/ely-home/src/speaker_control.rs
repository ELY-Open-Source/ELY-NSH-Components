//! 1512 SpeakerControl: a speaker: what plays with its transport and rail, and the volume. (compose 7fde77d6)

use ely_nsh_base::{HeadingVariant, MediaControlsVariant, StackVariant, VolumeControlVariant, heading, media_controls, stack, volume_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SpeakerControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SpeakerControlProps {
    /// What plays.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// It is playing.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// The position in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// The length in seconds.
    #[prop(default)]
    pub duration: Prop<f64>,
    /// The volume, 0 to 100.
    #[prop(default)]
    pub volume: Prop<f64>,
    /// A bar or meter volume.
    #[prop(default)]
    pub variant: Prop<SpeakerControlVariant>,
}

/// The looks of [`SpeakerControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpeakerControlVariant {
    /// A bar.
    #[default]
    Bar,
    /// A meter.
    Meter,
}

/// What a [`SpeakerControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SpeakerControlEvent {
    /// Play or pause was pressed.
    #[args(on)]
    Play(bool),
    /// The rail moved.
    #[args(seconds)]
    Seek(f64),
    /// The volume moved.
    #[args(level)]
    Volume(f64),
    /// Mute was switched.
    #[args(on)]
    Mute(bool),
}

/// a speaker: what plays with its transport and rail, and the volume.
#[component]
pub fn SpeakerControl(props: SpeakerControlProps, cx: Scope<SpeakerControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.title).variant(HeadingVariant::Section)
                )
                .child(
                    media_controls().label(copy::SC_LABEL()).playing(props.playing).at(props.at).duration(props.duration).buffered(props.duration).labels(split(copy::SC_WORDS())).variant(MediaControlsVariant::Bar)
                        .on_play(move |v: &bool| cx.emit(SpeakerControlEvent::Play(*v)))
                        .on_seek(move |s: &f64| cx.emit(SpeakerControlEvent::Seek(*s)))
                )
                .child(
                    volume_control().label(copy::SC_VOLUME()).value(props.volume).mute(copy::SC_MUTE()).unmute(copy::SC_UNMUTE())
                        .variant(Prop::bind(move || match props.variant.get() { SpeakerControlVariant::Bar => VolumeControlVariant::Bar, SpeakerControlVariant::Meter => VolumeControlVariant::Meter }))
                        .on_change(move |v: &f64| cx.emit(SpeakerControlEvent::Volume(*v)))
                        .on_mute(move |v: &bool| cx.emit(SpeakerControlEvent::Mute(*v)))
                )
        })
    })
}
