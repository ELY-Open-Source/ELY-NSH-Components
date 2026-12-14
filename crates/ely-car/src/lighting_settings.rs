//! 1681 LightingSettings: the lights: the headlamp switch on a click knob, and the extras to turn on. (compose eaaaed5c)

use ely_nsh_base::{CheckboxGroupVariant, StackVariant, checkbox_group, stack, stepped_knob};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LightingSettings`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LightingSettingsProps {
    /// The headlamp position: 0 off, 1 side lights, 2 auto, 3 on.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// The extras on.
    #[prop(default)]
    pub extras: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<LightingSettingsVariant>,
}

/// The looks of [`LightingSettings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LightingSettingsVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`LightingSettings`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LightingSettingsEvent {
    /// The knob was turned.
    #[args(mode)]
    Mode(u32),
    /// The extras changed.
    #[args(extras)]
    Extras(Vec<String>),
}

/// the lights: the headlamp switch on a click knob, and the extras to turn on.
#[component]
pub fn LightingSettings(props: LightingSettingsProps, cx: Scope<LightingSettingsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    stepped_knob().label(copy::LI_HEADLAMPS()).positions(split(copy::LI_MODES())).value(props.mode).on_change(move |i: &u32| cx.emit(LightingSettingsEvent::Mode(*i)))
                )
                .child(
                    checkbox_group().label(copy::LI_EXTRAS()).items(split(copy::LI_ITEMS())).hints(split(copy::LI_HINTS())).value(props.extras)
                        .variant(Prop::bind(move || match props.variant.get() { LightingSettingsVariant::List => CheckboxGroupVariant::List, LightingSettingsVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| cx.emit(LightingSettingsEvent::Extras(v.clone())))
                )
        })
    })
}
