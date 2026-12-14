//! 1521 RoomCard: one room on a card: the temperature above its name, how many devices run, a switch for all its lights, and a key to open it. (compose 7fde77d6)

use ely_nsh_base::{CardVariant, Size, card, power_toggle};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RoomCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RoomCardProps {
    /// The room.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The temperature, as shown.
    #[prop(default)]
    pub temperature: Prop<SharedString>,
    /// The devices on.
    #[prop(default)]
    pub devices: Prop<u32>,
    /// Its lights are on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Outline, ink or rail card.
    #[prop(default)]
    pub variant: Prop<RoomCardVariant>,
}

/// The looks of [`RoomCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RoomCardVariant {
    /// An outline card.
    #[default]
    Outline,
    /// An ink card.
    Ink,
    /// A rail card.
    Rail,
}

/// What a [`RoomCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RoomCardEvent {
    /// The room was opened.
    Open,
    /// All its lights were switched.
    #[args(on)]
    Lights(bool),
}

/// one room on a card: the temperature above its name, how many devices run, a switch for all its lights, and a key to open it.
#[component]
pub fn RoomCard(props: RoomCardProps, cx: Scope<RoomCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(props.name).meta(props.temperature).body(Prop::bind(move || SharedString::from(copy::RC_DEVICES().replace("{n}", &props.devices.get().to_string())))).action(copy::RC_OPEN())
                .variant(Prop::bind(move || match props.variant.get() { RoomCardVariant::Outline => CardVariant::Outline, RoomCardVariant::Ink => CardVariant::Ink, RoomCardVariant::Rail => CardVariant::Rail }))
                .on_action(move || cx.emit(RoomCardEvent::Open))
                .child(
                    power_toggle().label(copy::RC_LIGHTS()).on(copy::RC_ON()).off(copy::RC_OFF()).checked(props.checked).size(Size::Small).on_change(move |v: &bool| cx.emit(RoomCardEvent::Lights(*v)))
                )
        })
    })
}
