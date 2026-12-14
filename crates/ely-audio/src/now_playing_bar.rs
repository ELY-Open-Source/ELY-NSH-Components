//! 1368 NowPlayingBar: the bar along the bottom while music plays: the cover, the track and artist, play and the playhead, and the volume. (compose 39f40aa2)

use ely_nsh_base::{AvatarVariant, MediaControlsVariant, Size, StackVariant, TextVariant, avatar, media_controls, stack, text, volume_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NowPlayingBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NowPlayingBarProps {
    /// The cover picture.
    #[prop(default)]
    pub cover: Prop<SharedString>,
    /// The track.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The artist.
    #[prop(default)]
    pub artist: Prop<SharedString>,
    /// The playhead in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// The length in seconds.
    #[prop(default)]
    pub duration: Prop<f64>,
    /// It plays.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// The volume, 0 to 1.
    #[prop(default)]
    pub volume: Prop<f64>,
    /// Bar or float controls.
    #[prop(default)]
    pub variant: Prop<NowPlayingBarVariant>,
}

/// The looks of [`NowPlayingBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NowPlayingBarVariant {
    /// A bar.
    #[default]
    Bar,
    /// Floating keys.
    Float,
}

/// What a [`NowPlayingBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NowPlayingBarEvent {
    /// Play or pause was pressed.
    #[args(on)]
    Play(bool),
    /// The playhead moved.
    #[args(seconds)]
    Seek(f64),
    /// The volume moved.
    #[args(level)]
    Volume(f64),
}

/// the bar along the bottom while music plays: the cover, the track and artist, play and the playhead, and the volume.
#[component]
pub fn NowPlayingBar(props: NowPlayingBarProps, cx: Scope<NowPlayingBarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    avatar().name(props.title).src(props.cover).variant(AvatarVariant::Square).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            text().variant(TextVariant::Body).text(props.title)
                        )
                        .child(
                            text().variant(TextVariant::Muted).text(props.artist)
                        )
                )
                .child(
                    media_controls().label(copy::NP_CONTROLS()).playing(props.playing).at(props.at).duration(props.duration).buffered(props.duration).labels(split(copy::NP_KEYS()))
                        .variant(Prop::bind(move || match props.variant.get() { NowPlayingBarVariant::Bar => MediaControlsVariant::Bar, NowPlayingBarVariant::Float => MediaControlsVariant::Float }))
                        .on_play(move |v: &bool| cx.emit(NowPlayingBarEvent::Play(*v)))
                        .on_seek(move |s: &f64| cx.emit(NowPlayingBarEvent::Seek(*s)))
                )
                .child(
                    volume_control().label(copy::NP_VOLUME()).value(props.volume).mute(copy::NP_MUTE()).unmute(copy::NP_UNMUTE()).size(Size::Small).on_change(move |v: &f64| cx.emit(NowPlayingBarEvent::Volume(*v)))
                )
        })
    })
}
