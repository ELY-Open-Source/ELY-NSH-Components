//! 2102 DifficultySelect: choosing how hard the game is: each level as a card with what it changes, the challenge shown as rising bars, and a key to start. (compose d6285785)

use ely_nsh_base::{ButtonVariant, HeadingVariant, RadioGroupVariant, RatingVariant, StackVariant, button, heading, radio_group, rating, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DifficultySelect`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DifficultySelectProps {
    /// The chosen level.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Cards or a list.
    #[prop(default)]
    pub variant: Prop<DifficultySelectVariant>,
}

/// The looks of [`DifficultySelect`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DifficultySelectVariant {
    /// Cards.
    #[default]
    Card,
    /// A list.
    List,
}

/// What a [`DifficultySelect`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DifficultySelectEvent {
    /// The level changed.
    #[args(level)]
    Change(u32),
    /// The level was confirmed.
    #[args(level)]
    Confirm(u32),
}

/// choosing how hard the game is: each level as a card with what it changes, the challenge shown as rising bars, and a key to start.
#[component]
pub fn DifficultySelect(props: DifficultySelectProps, cx: Scope<DifficultySelectEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(props.value.get_untracked());
            effect(move || at.set(props.value.get()));
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::DS_TITLE()).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || split(copy::DS_LEVELS()).get(at.get() as usize).cloned().unwrap_or_default()))
                )
                .child(
                    radio_group().label(copy::DS_TITLE()).items(split(copy::DS_LEVELS())).hints(split(copy::DS_HINTS())).value(Prop::bind(move || at.get()))
                        .variant(Prop::bind(move || match props.variant.get() { DifficultySelectVariant::Card => RadioGroupVariant::Card, DifficultySelectVariant::List => RadioGroupVariant::List }))
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(DifficultySelectEvent::Change(*i)) })
                )
                .child(
                    rating().label(copy::DS_CHALLENGE()).total(4u32).value(Prop::bind(move || at.get() + 1)).step(copy::DS_STEP()).format(copy::DS_OF()).variant(RatingVariant::Bars).disabled(true)
                )
                .child(
                    button().label(copy::DS_START()).variant(ButtonVariant::Primary).on_press(move || cx.emit(DifficultySelectEvent::Confirm(at.get_untracked())))
                )
        })
    })
}
