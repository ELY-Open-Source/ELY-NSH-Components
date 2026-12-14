//! 1994 CastButton: sending a video to a screen: a cast key that opens the screens nearby, the one in use marked with a live dot, and a stop key. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, PopoverVariant, RadioGroupVariant, Size, StackVariant, StatusDotVariant, button, popover, radio_group, stack, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CastButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CastButtonProps {
    /// The screens nearby.
    #[prop(default)]
    pub devices: Prop<Vec<SharedString>>,
    /// What each screen is.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// The screen in use: 0 none, then each screen from 1.
    #[prop(default)]
    pub connected: Prop<u32>,
    /// A card or ink panel.
    #[prop(default)]
    pub variant: Prop<CastButtonVariant>,
}

/// The looks of [`CastButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CastButtonVariant {
    /// A card.
    #[default]
    Card,
    /// Ink.
    Ink,
}

/// What a [`CastButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CastButtonEvent {
    /// A screen was chosen.
    #[args(device)]
    Cast(u32),
    /// Casting stopped.
    Stop,
}

/// sending a video to a screen: a cast key that opens the screens nearby, the one in use marked with a live dot, and a stop key.
#[component]
pub fn CastButton(props: CastButtonProps, cx: Scope<CastButtonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let on = signal(props.connected.get_untracked());
            effect(move || on.set(props.connected.get()));
            let state = dynamic(move || { let c = on.get(); if c == 0 { status_dot().label(copy::CA_IDLE()).variant(StatusDotVariant::Offline).size(Size::Small).into_element() } else {
              stack().variant(StackVariant::Row)
                .child(status_dot().label(SharedString::from(copy::CA_ON().replace("{name}", &props.devices.with(|d| d.get(c as usize - 1).cloned().unwrap_or_default())))).variant(StatusDotVariant::Online).size(Size::Small))
                .child(button().label(copy::CA_STOP()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || { on.set(0); cx.emit(CastButtonEvent::Stop) })).into_element() } });
            popover().trigger(copy::CA_CAST()).title(copy::CA_TITLE()).close(copy::CA_CLOSE())
                .variant(Prop::bind(move || match props.variant.get() { CastButtonVariant::Card => PopoverVariant::Card, CastButtonVariant::Ink => PopoverVariant::Ink }))
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            radio_group().label(copy::CA_SCREENS()).items(props.devices).hints(props.kinds).value(Prop::bind(move || on.get().saturating_sub(1))).variant(RadioGroupVariant::List).size(Size::Small)
                                .on_change(move |i: &u32| { on.set(*i + 1); cx.emit(CastButtonEvent::Cast(*i)) })
                        )
                        .child(
                            state
                        )
                )
        })
    })
}
