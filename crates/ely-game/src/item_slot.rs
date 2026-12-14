//! 2110 ItemSlot: one slot: the item's picture in a frame, its stack count, its rarity, and an empty slot waiting to be filled. (compose d6285785)

use ely_nsh_base::{ButtonVariant, EmptyStateVariant, FrameVariant, ImageVariant, Size, StackVariant, button, empty_state, frame, image, label, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ItemSlot`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ItemSlotProps {
    /// The item; empty for an empty slot.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Its picture.
    #[prop(default)]
    pub icon: Prop<SharedString>,
    /// How many are stacked.
    #[prop(default)]
    pub count: Prop<u32>,
    /// Its rarity: 0 common to 4 legendary.
    #[prop(default)]
    pub rarity: Prop<u32>,
    /// Bracket or ruler frame.
    #[prop(default)]
    pub variant: Prop<ItemSlotVariant>,
}

/// The looks of [`ItemSlot`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ItemSlotVariant {
    /// A bracket frame.
    #[default]
    Bracket,
    /// A ruler frame.
    Ruler,
}

/// What a [`ItemSlot`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ItemSlotEvent {
    /// The item was used.
    Use,
}

/// one slot: the item's picture in a frame, its stack count, its rarity, and an empty slot waiting to be filled.
#[component]
pub fn ItemSlot(props: ItemSlotProps, cx: Scope<ItemSlotEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let tier = move || SharedString::from(ely_nsh_base::copy::parts(copy::IS_TIERS()).into_iter().nth(props.rarity.get() as usize).unwrap_or_default());
            let inside = dynamic(move || if props.name.with(|n| n.is_empty()) {
              empty_state().title(copy::IS_EMPTY()).body(copy::IS_EMPTY_HINT()).variant(EmptyStateVariant::Inline).into_element()
            } else {
              stack().variant(StackVariant::Column)
                .child(image().src(props.icon.get()).alt(props.name.get()).fallback(copy::IS_NO_ICON()).ratio(1.0).variant(ImageVariant::Plate))
                .child(stack().variant(StackVariant::Row)
                  .child(label().text(props.name.get()).note(SharedString::from(copy::IS_COUNT().replace("{n}", &props.count.get().to_string()))))
                  .child(button().label(copy::IS_USE()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(ItemSlotEvent::Use))))
                .into_element()
            });
            frame().tag(Prop::bind(tier))
                .variant(Prop::bind(move || match props.variant.get() { ItemSlotVariant::Bracket => FrameVariant::Bracket, ItemSlotVariant::Ruler => FrameVariant::Ruler }))
                .child(
                    inside
                )
        })
    })
}
