//! 0515 CardFreezeToggle: freezing a card on a rocker: a lamp while it is frozen and a note of what a frozen card still does. (compose 4b766c6f)

use ely_nsh_base::{CalloutVariant, LedIndicatorVariant, PanelVariant, RockerSwitchVariant, Size, StackVariant, callout, led_indicator, panel, rocker_switch, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CardFreezeToggle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CardFreezeToggleProps {
    /// The card's name.
    #[prop(default)]
    pub card: Prop<SharedString>,
    /// Whether the card is frozen.
    #[prop(default)]
    pub frozen: Prop<bool>,
    /// Accent or ink rocker.
    #[prop(default)]
    pub variant: Prop<CardFreezeToggleVariant>,
    /// The rocker's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`CardFreezeToggle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CardFreezeToggleVariant {
    /// An accent rocker.
    #[default]
    Accent,
    /// An ink rocker.
    Ink,
}

/// What a [`CardFreezeToggle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CardFreezeToggleEvent {
    /// The card was frozen or unfrozen.
    #[args(frozen)]
    Change(bool),
}

/// freezing a card on a rocker: a lamp while it is frozen and a note of what a frozen card still does.
#[component]
pub fn CardFreezeToggle(props: CardFreezeToggleProps, cx: Scope<CardFreezeToggleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let on = signal(false);
            effect(move || on.set(props.frozen.get()));
            panel().title(props.card).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            rocker_switch().label(copy::FZ_LABEL()).on(copy::FZ_ON()).off(copy::FZ_OFF()).checked(Prop::bind(move || on.get())).size(props.size)
                                .variant(Prop::bind(move || match props.variant.get() { CardFreezeToggleVariant::Accent => RockerSwitchVariant::Accent, CardFreezeToggleVariant::Ink => RockerSwitchVariant::Ink }))
                                .on_change(move |v: &bool| { on.set(*v); cx.emit(CardFreezeToggleEvent::Change(*v)) })
                        )
                        .child(
                            led_indicator().label(copy::FZ_LAMP()).lit(Prop::bind(move || on.get())).on(copy::FZ_LAMP_ON()).off(copy::FZ_LAMP_OFF()).variant(LedIndicatorVariant::Signal)
                        )
                )
                .child(
                    callout().variant(CalloutVariant::Note)
                        .title(Prop::bind(move || SharedString::from(if on.get() { copy::FZ_FROZEN() } else { copy::FZ_ACTIVE() })))
                        .body(Prop::bind(move || SharedString::from(if on.get() { copy::FZ_FROZEN_BODY() } else { copy::FZ_ACTIVE_BODY() })))
                )
        })
    })
}
