//! 1531 NightModeToggle: night mode: a rocker, and the hours it runs from and to. (compose 7fde77d6)

use ely_nsh_base::{RockerSwitchVariant, Size, StackVariant, TimePickerVariant, rocker_switch, stack, time_picker};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NightModeToggle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NightModeToggleProps {
    /// Night mode is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// When it starts, as HH:MM.
    #[prop(default)]
    pub from: Prop<SharedString>,
    /// When it ends, as HH:MM.
    #[prop(default)]
    pub to: Prop<SharedString>,
    /// Accent or ink rocker.
    #[prop(default)]
    pub variant: Prop<NightModeToggleVariant>,
}

/// The looks of [`NightModeToggle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NightModeToggleVariant {
    /// An accent rocker.
    #[default]
    Accent,
    /// An ink rocker.
    Ink,
}

/// What a [`NightModeToggle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NightModeToggleEvent {
    /// Night mode was switched.
    #[args(on)]
    Change(bool),
    /// The start changed.
    #[args(time)]
    From(String),
    /// The end changed.
    #[args(time)]
    To(String),
}

/// night mode: a rocker, and the hours it runs from and to.
#[component]
pub fn NightModeToggle(props: NightModeToggleProps, cx: Scope<NightModeToggleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    rocker_switch().label(copy::NM_LABEL()).on(copy::NM_ON()).off(copy::NM_OFF()).checked(props.checked)
                        .variant(Prop::bind(move || match props.variant.get() { NightModeToggleVariant::Accent => RockerSwitchVariant::Accent, NightModeToggleVariant::Ink => RockerSwitchVariant::Ink }))
                        .on_change(move |v: &bool| cx.emit(NightModeToggleEvent::Change(*v)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            time_picker().label(copy::NM_FROM()).value(props.from).size(Size::Small).variant(TimePickerVariant::Box).on_change(move |t: &String| cx.emit(NightModeToggleEvent::From(t.clone())))
                        )
                        .child(
                            time_picker().label(copy::NM_TO()).value(props.to).size(Size::Small).variant(TimePickerVariant::Box).on_change(move |t: &String| cx.emit(NightModeToggleEvent::To(t.clone())))
                        )
                )
        })
    })
}
