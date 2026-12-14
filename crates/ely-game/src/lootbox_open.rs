//! 2152 LootboxOpen: opening a crate: the sealed crate with an open key, then the item inside revealed with its rarity, and a key to open another. (compose d6285785)

use ely_nsh_base::{ButtonVariant, FrameVariant, HeadingVariant, ImageVariant, Size, StackVariant, button, frame, heading, image, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LootboxOpen`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LootboxOpenProps {
    /// The crate's picture.
    #[prop(default)]
    pub crate_art: Prop<SharedString>,
    /// What is inside.
    #[prop(default)]
    pub item: Prop<SharedString>,
    /// Its picture.
    #[prop(default)]
    pub picture: Prop<SharedString>,
    /// Its rarity: 0 common to 4 legendary.
    #[prop(default)]
    pub rarity: Prop<u32>,
    /// Crates left to open.
    #[prop(default)]
    pub left: Prop<u32>,
    /// Bracket or ruler frame.
    #[prop(default)]
    pub variant: Prop<LootboxOpenVariant>,
}

/// The looks of [`LootboxOpen`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LootboxOpenVariant {
    /// A bracket frame.
    #[default]
    Bracket,
    /// A ruler frame.
    Ruler,
}

/// What a [`LootboxOpen`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LootboxOpenEvent {
    /// A crate was opened.
    Open,
}

/// opening a crate: the sealed crate with an open key, then the item inside revealed with its rarity, and a key to open another.
#[component]
pub fn LootboxOpen(props: LootboxOpenProps, cx: Scope<LootboxOpenEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let opened = signal(false);
            let tier = move || SharedString::from(ely_nsh_base::copy::parts(copy::LX_TIERS()).into_iter().nth(props.rarity.get() as usize).unwrap_or_default());
            let stage = dynamic(move || if opened.get() {
              stack().variant(StackVariant::Column)
                .child(image().src(props.picture.get()).alt(props.item.get()).fallback(copy::LX_NO_PICTURE()).ratio(1.0).variant(ImageVariant::Bleed))
                .child(heading().text(props.item.get()).index(tier()).variant(HeadingVariant::Title))
                .child(button().label(copy::LX_AGAIN()).variant(ButtonVariant::Outline).disabled(props.left.get() == 0).on_press(move || { opened.set(false) })).into_element()
            } else {
              stack().variant(StackVariant::Column)
                .child(image().src(props.crate_art.get()).alt(copy::LX_CRATE()).fallback(copy::LX_NO_PICTURE()).ratio(1.0).variant(ImageVariant::Plate))
                .child(button().label(copy::LX_OPEN()).variant(ButtonVariant::Primary).size(Size::Large).on_press(move || { opened.set(true); cx.emit(LootboxOpenEvent::Open) })).into_element()
            });
            frame().tag(Prop::bind(move || SharedString::from(copy::LX_LEFT().replace("{n}", &props.left.get().to_string()))))
                .variant(Prop::bind(move || match props.variant.get() { LootboxOpenVariant::Bracket => FrameVariant::Bracket, LootboxOpenVariant::Ruler => FrameVariant::Ruler }))
                .child(
                    stage
                )
        })
    })
}
