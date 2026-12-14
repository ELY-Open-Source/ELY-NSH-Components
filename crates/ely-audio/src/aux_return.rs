//! 1299 AuxReturn: an effect return channel: its name, the effect it runs, a double knob for level and pan, and a mute key. (compose 39f40aa2)

use ely_nsh_base::{DualKnobEvent, PanelVariant, Size, ToggleButtonVariant, dropdown_menu, dual_knob, panel, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AuxReturn`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AuxReturnProps {
    /// The return name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The effects it can run.
    #[prop(default)]
    pub effects: Prop<Vec<SharedString>>,
    /// The effect running.
    #[prop(default)]
    pub effect: Prop<u32>,
    /// The level, 0 to 1.
    #[prop(default)]
    pub level: Prop<f32>,
    /// The pan, 0 left to 1 right.
    #[prop(default)]
    pub pan: Prop<f32>,
    /// Ruled or inset panel.
    #[prop(default)]
    pub variant: Prop<AuxReturnVariant>,
}

/// The looks of [`AuxReturn`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AuxReturnVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inset panel.
    Inset,
}

/// What a [`AuxReturn`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AuxReturnEvent {
    /// Another effect was chosen.
    #[args(index)]
    Effect(u32),
    /// A ring moved: 0 level, 1 pan.
    #[args(ring, value)]
    Change(u32, f32),
    /// Mute was pressed.
    #[args(on)]
    Mute(bool),
}

/// an effect return channel: its name, the effect it runs, a double knob for level and pan, and a mute key.
#[component]
pub fn AuxReturn(props: AuxReturnProps, cx: Scope<AuxReturnEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.name).meta(copy::AX_META()).variant(Prop::bind(move || match props.variant.get() { AuxReturnVariant::Ruled => PanelVariant::Ruled, AuxReturnVariant::Inset => PanelVariant::Inset }))
                .child(
                    dropdown_menu().label(copy::AX_EFFECT()).trigger(copy::AX_PICK()).checked(copy::AX_CHECKED()).items(props.effects).value(props.effect).size(Size::Small).on_change(move |i: &u32| cx.emit(AuxReturnEvent::Effect(*i)))
                )
                .child(
                    dual_knob().labels(split(copy::AX_RINGS())).outer(props.level).inner(props.pan).size(Size::Small)
                        .on_change(move |e: &DualKnobEvent| { let DualKnobEvent::Change(k, v) = e; cx.emit(AuxReturnEvent::Change(*k, *v)) })
                )
                .child(
                    toggle_button().label(copy::AX_MUTE()).variant(ToggleButtonVariant::Ink).size(Size::Small).on_change(move |v: &bool| cx.emit(AuxReturnEvent::Mute(*v)))
                )
        })
    })
}
