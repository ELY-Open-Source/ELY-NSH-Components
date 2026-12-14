//! 2113 RarityFrame: an item's picture inside a drafting frame tagged with its rarity, the rarest ones marked with a vermilion badge. (compose d6285785)

use ely_nsh_base::{BadgeVariant, CaptionVariant, FrameVariant, ImageVariant, Size, StackVariant, badge, caption, frame, image, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RarityFrame`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RarityFrameProps {
    /// The picture.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The item.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Its rarity: 0 common to 4 legendary.
    #[prop(default)]
    pub rarity: Prop<u32>,
    /// Bracket or ruler frame.
    #[prop(default)]
    pub variant: Prop<RarityFrameVariant>,
}

/// The looks of [`RarityFrame`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RarityFrameVariant {
    /// A bracket frame.
    #[default]
    Bracket,
    /// A ruler frame.
    Ruler,
}

/// an item's picture inside a drafting frame tagged with its rarity, the rarest ones marked with a vermilion badge.
#[component]
pub fn RarityFrame(props: RarityFrameProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let tier = move || SharedString::from(ely_nsh_base::copy::parts(copy::RF_TIERS()).into_iter().nth(props.rarity.get() as usize).unwrap_or_default());
            frame().tag(Prop::bind(tier))
                .variant(Prop::bind(move || match props.variant.get() { RarityFrameVariant::Bracket => FrameVariant::Bracket, RarityFrameVariant::Ruler => FrameVariant::Ruler }))
                .child(
                    image().src(props.src).alt(props.name).fallback(copy::RF_NO_ICON()).ratio(1.0).variant(ImageVariant::Bleed)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            caption().text(props.name).variant(CaptionVariant::Figure)
                        )
                        .child(
                            badge().label(Prop::bind(tier)).size(Size::Small).variant(Prop::bind(move || if props.rarity.get() >= 3 { BadgeVariant::Accent } else { BadgeVariant::Outline }))
                        )
                )
        })
    })
}
