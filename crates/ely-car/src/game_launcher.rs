//! 1662 GameLauncher: games to play while parked, a card each with its players, and whether a controller is linked. (compose eaaaed5c)

use ely_nsh_base::{CardGridVariant, HeadingVariant, Size, StackVariant, StatusDotVariant, card_grid, heading, stack, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GameLauncher`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GameLauncherProps {
    /// The games.
    #[prop(default)]
    pub games: Prop<Vec<SharedString>>,
    /// Each game's players.
    #[prop(default)]
    pub players: Prop<Vec<SharedString>>,
    /// A controller is linked.
    #[prop(default)]
    pub connected: Prop<bool>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<GameLauncherVariant>,
}

/// The looks of [`GameLauncher`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GameLauncherVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`GameLauncher`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GameLauncherEvent {
    /// A game was picked.
    #[args(game)]
    Launch(u32),
}

/// games to play while parked, a card each with its players, and whether a controller is linked.
#[component]
pub fn GameLauncher(props: GameLauncherProps, cx: Scope<GameLauncherEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::GL_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            status_dot().label(Prop::bind(move || SharedString::from(if props.connected.get() { copy::GL_PAD() } else { copy::GL_NO_PAD() }))).variant(Prop::bind(move || if props.connected.get() { StatusDotVariant::Online } else { StatusDotVariant::Idle })).size(Size::Small)
                        )
                )
                .child(
                    card_grid().label(copy::GL_TITLE()).titles(props.games).meta(props.players)
                        .variant(Prop::bind(move || match props.variant.get() { GameLauncherVariant::Grid => CardGridVariant::Grid, GameLauncherVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| cx.emit(GameLauncherEvent::Launch(*i)))
                )
        })
    })
}
