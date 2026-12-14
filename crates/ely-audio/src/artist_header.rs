//! 1373 ArtistHeader: the top of an artist's page: the photo, the name in large type, monthly listeners, and keys to play and follow. (compose 39f40aa2)

use ely_nsh_base::{AvatarVariant, ButtonVariant, HeadingVariant, Size, StackVariant, TextVariant, ToggleButtonVariant, avatar, button, heading, stack, text, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ArtistHeader`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ArtistHeaderProps {
    /// The artist.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The artist's photo.
    #[prop(default)]
    pub photo: Prop<SharedString>,
    /// Monthly listeners.
    #[prop(default)]
    pub listeners: Prop<u32>,
    /// You follow them.
    #[prop(default)]
    pub pressed: Prop<bool>,
    /// Round or square photo.
    #[prop(default)]
    pub variant: Prop<ArtistHeaderVariant>,
}

/// The looks of [`ArtistHeader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ArtistHeaderVariant {
    /// A round photo.
    #[default]
    Round,
    /// A square photo.
    Square,
}

/// What a [`ArtistHeader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ArtistHeaderEvent {
    /// Play was pressed.
    Play,
    /// Follow was switched.
    #[args(on)]
    Follow(bool),
}

/// the top of an artist's page: the photo, the name in large type, monthly listeners, and keys to play and follow.
#[component]
pub fn ArtistHeader(props: ArtistHeaderProps, cx: Scope<ArtistHeaderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let heard = move || SharedString::from(copy::AH_LISTENERS().replace("{n}", &props.listeners.get().to_string()));
            stack().variant(StackVariant::Row)
                .child(
                    avatar().name(props.name).src(props.photo).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { ArtistHeaderVariant::Round => AvatarVariant::Round, ArtistHeaderVariant::Square => AvatarVariant::Square }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            heading().text(props.name).variant(HeadingVariant::Display)
                        )
                        .child(
                            text().variant(TextVariant::Muted).text(Prop::bind(heard))
                        )
                        .child(
                            stack().variant(StackVariant::Row)
                                .child(
                                    button().label(copy::AH_PLAY()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(ArtistHeaderEvent::Play))
                                )
                                .child(
                                    toggle_button().label(copy::AH_FOLLOW()).pressed(props.pressed).variant(ToggleButtonVariant::Ink).size(Size::Small).on_change(move |v: &bool| cx.emit(ArtistHeaderEvent::Follow(*v)))
                                )
                        )
                )
        })
    })
}
