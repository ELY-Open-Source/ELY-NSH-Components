//! 2121 SkinSelector: skins for a hero: each one's picture to swipe through, its name and rarity, owned or its price, and a key to wear or buy it. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CarouselVariant, StackVariant, button, carousel, label, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SkinSelector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SkinSelectorProps {
    /// Each skin's picture.
    #[prop(default)]
    pub pictures: Prop<Vec<SharedString>>,
    /// The skins.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each skin's price; empty when owned.
    #[prop(default)]
    pub prices: Prop<Vec<SharedString>>,
    /// The skin worn.
    #[prop(default)]
    pub worn: Prop<u32>,
    /// Full or peeking slides.
    #[prop(default)]
    pub variant: Prop<SkinSelectorVariant>,
}

/// The looks of [`SkinSelector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SkinSelectorVariant {
    /// Full slides.
    #[default]
    Full,
    /// Peeking slides.
    Peek,
}

/// What a [`SkinSelector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SkinSelectorEvent {
    /// An owned skin was worn.
    #[args(skin)]
    Wear(u32),
    /// A skin was bought.
    #[args(skin)]
    Buy(u32),
}

/// skins for a hero: each one's picture to swipe through, its name and rarity, owned or its price, and a key to wear or buy it.
#[component]
pub fn SkinSelector(props: SkinSelectorProps, cx: Scope<SkinSelectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(props.worn.get_untracked());
            effect(move || at.set(props.worn.get()));
            let price = move || props.prices.with(|p| p.get(at.get() as usize).cloned().unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    carousel().label(copy::SN_TITLE()).images(props.pictures).captions(props.names).value(Prop::bind(move || at.get())).labels(split(copy::SN_KEYS()))
                        .variant(Prop::bind(move || match props.variant.get() { SkinSelectorVariant::Full => CarouselVariant::Full, SkinSelectorVariant::Peek => CarouselVariant::Peek }))
                        .on_change(move |i: &u32| at.set(*i))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            label().text(Prop::bind(move || props.names.with(|n| n.get(at.get() as usize).cloned().unwrap_or_default())))
                                .note(Prop::bind(move || if at.get() == props.worn.get() { SharedString::from(copy::SN_WORN()) } else if price().is_empty() { SharedString::from(copy::SN_OWNED()) } else { price() }))
                        )
                        .child(
                            button().variant(ButtonVariant::Primary)
                                .label(Prop::bind(move || SharedString::from(if price().is_empty() { copy::SN_WEAR() } else { copy::SN_BUY() })))
                                .on_press(move || { let i = at.get_untracked(); if price().is_empty() { cx.emit(SkinSelectorEvent::Wear(i)) } else { cx.emit(SkinSelectorEvent::Buy(i)) } })
                        )
                )
        })
    })
}
