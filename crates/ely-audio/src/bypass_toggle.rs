//! 1366 BypassToggle: turning an effect off without removing it: a rocker with the effect's name, and a lamp lit while the effect is in. (compose 39f40aa2)

use ely_nsh_base::{LedIndicatorVariant, RockerSwitchVariant, Size, StackVariant, led_indicator, rocker_switch, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BypassToggle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BypassToggleProps {
    /// The effect's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The effect is in.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Accent or ink rocker.
    #[prop(default)]
    pub variant: Prop<BypassToggleVariant>,
}

/// The looks of [`BypassToggle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BypassToggleVariant {
    /// An accent rocker.
    #[default]
    Accent,
    /// An ink rocker.
    Ink,
}

/// What a [`BypassToggle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BypassToggleEvent {
    /// The effect was switched in or out.
    #[args(active)]
    Change(bool),
}

/// turning an effect off without removing it: a rocker with the effect's name, and a lamp lit while the effect is in.
#[component]
pub fn BypassToggle(props: BypassToggleProps, cx: Scope<BypassToggleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let active = signal(props.checked.get_untracked());
            effect(move || active.set(props.checked.get()));
            stack().variant(StackVariant::Row)
                .child(
                    rocker_switch().label(props.name).on(copy::BY_IN()).off(copy::BY_OUT()).checked(Prop::bind(move || active.get())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { BypassToggleVariant::Accent => RockerSwitchVariant::Accent, BypassToggleVariant::Ink => RockerSwitchVariant::Ink }))
                        .on_change(move |v: &bool| { active.set(*v); cx.emit(BypassToggleEvent::Change(*v)) })
                )
                .child(
                    led_indicator().label(copy::BY_LAMP()).lit(Prop::bind(move || active.get())).on(copy::BY_LIT()).off(copy::BY_DARK()).variant(LedIndicatorVariant::Accent).size(Size::Small)
                )
        })
    })
}
