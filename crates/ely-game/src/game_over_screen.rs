//! 2105 GameOverScreen: the run has ended: the defeat in large type, how long the player lasted with the foes beaten and score, and keys to retry, load the last save or quit. (compose d6285785)

use ely_nsh_base::{ButtonVariant, FullscreenModalVariant, HeadingVariant, button, fullscreen_modal, heading, kpi_strip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GameOverScreen`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GameOverScreenProps {
    /// Whether it shows.
    #[prop(default)]
    pub open: Prop<bool>,
    /// How long the run lasted.
    #[prop(default)]
    pub lasted: Prop<SharedString>,
    /// Foes beaten.
    #[prop(default)]
    pub beaten: Prop<u32>,
    /// The score.
    #[prop(default)]
    pub score: Prop<u32>,
    /// A card or ink screen.
    #[prop(default)]
    pub variant: Prop<GameOverScreenVariant>,
}

/// The looks of [`GameOverScreen`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GameOverScreenVariant {
    /// A card.
    #[default]
    Card,
    /// Ink.
    Ink,
}

/// What a [`GameOverScreen`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GameOverScreenEvent {
    /// Retry was pressed.
    Retry,
    /// Load last save was pressed.
    Load,
    /// Quit was pressed.
    Quit,
}

/// the run has ended: the defeat in large type, how long the player lasted with the foes beaten and score, and keys to retry, load the last save or quit.
#[component]
pub fn GameOverScreen(props: GameOverScreenProps, cx: Scope<GameOverScreenEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            fullscreen_modal().open(props.open).title(copy::GO_TITLE()).close(copy::GO_QUIT()).action(copy::GO_RETRY())
                .variant(Prop::bind(move || match props.variant.get() { GameOverScreenVariant::Card => FullscreenModalVariant::Card, GameOverScreenVariant::Ink => FullscreenModalVariant::Ink }))
                .on_action(move || cx.emit(GameOverScreenEvent::Retry)).on_close(move || cx.emit(GameOverScreenEvent::Quit))
                .child(
                    heading().text(copy::GO_HEADLINE()).variant(HeadingVariant::Display)
                )
                .child(
                    kpi_strip().label(copy::GO_STATS()).items(split(copy::GO_TERMS()))
                        .values(Prop::bind(move || vec![props.lasted.get(), SharedString::from(props.beaten.get().to_string()), SharedString::from(props.score.get().to_string())]))
                )
                .child(
                    button().label(copy::GO_LOAD()).variant(ButtonVariant::Outline).on_press(move || cx.emit(GameOverScreenEvent::Load))
                )
        })
    })
}
