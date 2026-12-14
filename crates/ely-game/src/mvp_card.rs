//! 2141 MvpCard: the player of the match: their face, name and hero, the number that earned it, an MVP badge, and a key to commend them. (compose d6285785)

use ely_nsh_base::{AvatarVariant, BadgeVariant, ButtonVariant, CardVariant, HeadingVariant, NumberDisplayVariant, Size, StackVariant, avatar, badge, button, card, heading, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MvpCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MvpCardProps {
    /// The player.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The hero they played.
    #[prop(default)]
    pub hero: Prop<SharedString>,
    /// What the number counts.
    #[prop(default)]
    pub feat: Prop<SharedString>,
    /// The number.
    #[prop(default)]
    pub value: Prop<f64>,
    /// Outline or ink card.
    #[prop(default)]
    pub variant: Prop<MvpCardVariant>,
}

/// The looks of [`MvpCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MvpCardVariant {
    /// Outline.
    #[default]
    Outline,
    /// Ink.
    Ink,
}

/// What a [`MvpCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MvpCardEvent {
    /// The commend key was pressed.
    Commend,
}

/// the player of the match: their face, name and hero, the number that earned it, an MVP badge, and a key to commend them.
#[component]
pub fn MvpCard(props: MvpCardProps, cx: Scope<MvpCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let done = signal(false);
            card().variant(Prop::bind(move || match props.variant.get() { MvpCardVariant::Outline => CardVariant::Outline, MvpCardVariant::Ink => CardVariant::Ink }))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar().name(props.name).variant(AvatarVariant::Ink).size(Size::Large)
                        )
                        .child(
                            heading().text(props.name).index(props.hero).variant(HeadingVariant::Title)
                        )
                        .child(
                            badge().label(copy::MV_BADGE()).variant(BadgeVariant::Accent)
                        )
                )
                .child(
                    number_display().label(props.feat).value(props.value).decimals(0u32).variant(NumberDisplayVariant::Plain).size(Size::Large)
                )
                .child(
                    button().variant(ButtonVariant::Outline).size(Size::Small).disabled(Prop::bind(move || done.get()))
                        .label(Prop::bind(move || SharedString::from(if done.get() { copy::MV_COMMENDED() } else { copy::MV_COMMEND() })))
                        .on_press(move || { done.set(true); cx.emit(MvpCardEvent::Commend) })
                )
        })
    })
}
