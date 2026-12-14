//! 1349 EffectRack: a rack of effects in order: the rack with each effect's width and the space left, and a key to add an effect. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, HeadingVariant, ModuleRackEvent, ModuleRackVariant, Size, StackVariant, button, heading, module_rack, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EffectRack`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EffectRackProps {
    /// The effects, left to right.
    #[prop(default)]
    pub effects: Prop<Vec<SharedString>>,
    /// Each effect's width in HP.
    #[prop(default)]
    pub widths: Prop<Vec<u32>>,
    /// The rack's width in HP.
    #[prop(default)]
    pub total: Prop<u32>,
    /// Bone or ink rack.
    #[prop(default)]
    pub variant: Prop<EffectRackVariant>,
}

/// The looks of [`EffectRack`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EffectRackVariant {
    /// A bone rack.
    #[default]
    Bone,
    /// An ink rack.
    Ink,
}

/// What a [`EffectRack`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EffectRackEvent {
    /// An effect moved to another slot.
    #[args(from, to)]
    Move(u32, u32),
    /// Add was pressed.
    Add,
}

/// a rack of effects in order: the rack with each effect's width and the space left, and a key to add an effect.
#[component]
pub fn EffectRack(props: EffectRackProps, cx: Scope<EffectRackEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::ER_TITLE()).index(Prop::bind(move || SharedString::from(props.effects.with(|e| e.len()).to_string()))).variant(HeadingVariant::Section)
                )
                .child(
                    module_rack().label(copy::ER_RACK()).modules(props.effects).values(props.widths).total(props.total).labels(split(copy::ER_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { EffectRackVariant::Bone => ModuleRackVariant::Bone, EffectRackVariant::Ink => ModuleRackVariant::Ink }))
                        .on_move(move |e: &ModuleRackEvent| { let ModuleRackEvent::Move(a, b) = e; cx.emit(EffectRackEvent::Move(*a, *b)) })
                )
                .child(
                    button().label(copy::ER_ADD()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(EffectRackEvent::Add))
                )
        })
    })
}
