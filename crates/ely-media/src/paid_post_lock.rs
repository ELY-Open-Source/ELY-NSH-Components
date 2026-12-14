//! 2037 PaidPostLock: a post behind a paywall: its first lines, then hatched placeholder lines where the rest would be, the price and an unlock key. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, CalloutVariant, HeadingVariant, SkeletonVariant, StackVariant, TextVariant, button, callout, heading, skeleton, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PaidPostLock`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PaidPostLockProps {
    /// The post.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The lines shown free.
    #[prop(default)]
    pub teaser: Prop<SharedString>,
    /// The price to unlock.
    #[prop(default)]
    pub price: Prop<SharedString>,
    /// Lines or a card.
    #[prop(default)]
    pub variant: Prop<PaidPostLockVariant>,
}

/// The looks of [`PaidPostLock`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PaidPostLockVariant {
    /// Lines.
    #[default]
    Lines,
    /// A card.
    Card,
}

/// What a [`PaidPostLock`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaidPostLockEvent {
    /// The unlock key was pressed.
    Unlock,
}

/// a post behind a paywall: its first lines, then hatched placeholder lines where the rest would be, the price and an unlock key.
#[component]
pub fn PaidPostLock(props: PaidPostLockProps, cx: Scope<PaidPostLockEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.title).variant(HeadingVariant::Title)
                )
                .child(
                    text().text(props.teaser).variant(TextVariant::Body)
                )
                .child(
                    skeleton().label(copy::PL_HIDDEN()).lines(4u32)
                        .variant(Prop::bind(move || match props.variant.get() { PaidPostLockVariant::Lines => SkeletonVariant::Lines, PaidPostLockVariant::Card => SkeletonVariant::Card }))
                )
                .child(
                    callout().title(copy::PL_LOCKED()).body(Prop::bind(move || SharedString::from(copy::PL_PRICE().replace("{price}", &props.price.get())))).variant(CalloutVariant::Note)
                )
                .child(
                    button().label(copy::PL_UNLOCK()).variant(ButtonVariant::Accent).on_press(move || cx.emit(PaidPostLockEvent::Unlock))
                )
        })
    })
}
