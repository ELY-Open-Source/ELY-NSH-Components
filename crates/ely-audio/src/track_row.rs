//! 1374 TrackRow: one track in a list: its number, cover, title and artist, a lamp while it plays, its length, and a key to like it. (compose 39f40aa2)

use ely_nsh_base::{AvatarVariant, ButtonVariant, LedIndicatorVariant, Size, StackVariant, TextVariant, ToggleButtonVariant, avatar, button, led_indicator, stack, text, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrackRow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrackRowProps {
    /// The track number.
    #[prop(default)]
    pub index: Prop<u32>,
    /// The cover picture.
    #[prop(default)]
    pub cover: Prop<SharedString>,
    /// The track.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The artist.
    #[prop(default)]
    pub artist: Prop<SharedString>,
    /// The length as m:ss.
    #[prop(default)]
    pub duration: Prop<SharedString>,
    /// It plays.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// You like it.
    #[prop(default)]
    pub pressed: Prop<bool>,
    /// Square or round cover.
    #[prop(default)]
    pub variant: Prop<TrackRowVariant>,
}

/// The looks of [`TrackRow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrackRowVariant {
    /// A square cover.
    #[default]
    Square,
    /// A round cover.
    Round,
}

/// What a [`TrackRow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TrackRowEvent {
    /// The track was pressed.
    Play,
    /// Like was switched.
    #[args(on)]
    Like(bool),
}

/// one track in a list: its number, cover, title and artist, a lamp while it plays, its length, and a key to like it.
#[component]
pub fn TrackRow(props: TrackRowProps, cx: Scope<TrackRowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(props.index.get().to_string())))
                )
                .child(
                    avatar().name(props.title).src(props.cover).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { TrackRowVariant::Square => AvatarVariant::Square, TrackRowVariant::Round => AvatarVariant::Round }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            button().label(props.title).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(TrackRowEvent::Play))
                        )
                        .child(
                            text().variant(TextVariant::Muted).text(props.artist)
                        )
                )
                .child(
                    led_indicator().label(copy::TW_NOW()).lit(props.playing).on(copy::TW_ON()).off(copy::TW_OFF()).variant(LedIndicatorVariant::Accent).size(Size::Small)
                )
                .child(
                    text().variant(TextVariant::Muted).text(props.duration)
                )
                .child(
                    toggle_button().label(copy::TW_LIKE()).pressed(props.pressed).variant(ToggleButtonVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(TrackRowEvent::Like(*v)))
                )
        })
    })
}
