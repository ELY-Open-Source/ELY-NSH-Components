//! 1296 InsertSlots: the effects inserted on a channel, in order: per slot a bypass key, the effect name or an empty slot to fill, and a key to remove it. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, HeadingVariant, IconButtonVariant, IconGlyph, Size, StackVariant, button, heading, icon_button, power_toggle, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InsertSlots`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InsertSlotsProps {
    /// The effect in each slot; empty is a free slot.
    #[prop(default)]
    pub slots: Prop<Vec<SharedString>>,
    /// The slots bypassed.
    #[prop(default)]
    pub bypassed: Prop<Vec<u32>>,
    /// Outline or quiet keys.
    #[prop(default)]
    pub variant: Prop<InsertSlotsVariant>,
}

/// The looks of [`InsertSlots`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InsertSlotsVariant {
    /// Outlined keys.
    #[default]
    Outline,
    /// Quiet keys.
    Quiet,
}

/// What a [`InsertSlots`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InsertSlotsEvent {
    /// A slot was opened.
    #[args(slot)]
    Open(u32),
    /// A slot's bypass was pressed.
    #[args(slot, on)]
    Bypass(u32, bool),
    /// A slot was cleared.
    #[args(slot)]
    Remove(u32),
}

/// the effects inserted on a channel, in order: per slot a bypass key, the effect name or an empty slot to fill, and a key to remove it.
#[component]
pub fn InsertSlots(props: InsertSlotsProps, cx: Scope<InsertSlotsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let off = signal(props.bypassed.get_untracked());
            effect(move || off.set(props.bypassed.get()));
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.slots.get().into_iter().enumerate().map(move |(i, s)| { let i = i as u32; let empty = s.is_empty();
                stack().variant(StackVariant::Row)
                    .child(power_toggle().label(SharedString::from(copy::IS_BYPASS().replace("{n}", &(i + 1).to_string()))).on(copy::IS_ACTIVE()).off(copy::IS_BYPASSED()).checked(!off.with(|b| b.contains(&i))).size(Size::Small).disabled(empty)
                        .on_change(move |v: &bool| { off.update(|b| if *v { b.retain(|x| *x != i) } else { b.push(i) }); cx.emit(InsertSlotsEvent::Bypass(i, !*v)) }))
                    .child(button().label(if empty { SharedString::from(copy::IS_EMPTY()) } else { s }).size(Size::Small).variant(match props.variant.get() { InsertSlotsVariant::Outline => ButtonVariant::Outline, InsertSlotsVariant::Quiet => ButtonVariant::Quiet })
                        .on_press(move || cx.emit(InsertSlotsEvent::Open(i))))
                    .child(icon_button().glyph(IconGlyph::Close).label(SharedString::from(copy::IS_REMOVE().replace("{n}", &(i + 1).to_string()))).variant(IconButtonVariant::Quiet).size(Size::Small).disabled(empty)
                        .on_press(move || cx.emit(InsertSlotsEvent::Remove(i)))) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::IS_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    rows
                )
        })
    })
}
