//! 2167 TilePalette: the tiles to paint with: sixteen tiles of the chosen tileset on pads, the tilesets as banks, and the tile in hand named. (compose d6285785)

use ely_nsh_base::{PadGridEvent, PadGridVariant, StackVariant, label, pad_grid, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TilePalette`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TilePaletteProps {
    /// The sixteen tiles of a set.
    #[prop(default)]
    pub tiles: Prop<Vec<SharedString>>,
    /// The tilesets.
    #[prop(default)]
    pub sets: Prop<Vec<SharedString>>,
    /// Rubber or ink pads.
    #[prop(default)]
    pub variant: Prop<TilePaletteVariant>,
}

/// The looks of [`TilePalette`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TilePaletteVariant {
    /// Rubber pads.
    #[default]
    Rubber,
    /// Ink pads.
    Ink,
}

/// What a [`TilePalette`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TilePaletteEvent {
    /// A tile was picked: its index and set.
    #[args(tile, set)]
    Pick(u32, u32),
}

/// the tiles to paint with: sixteen tiles of the chosen tileset on pads, the tilesets as banks, and the tile in hand named.
#[component]
pub fn TilePalette(props: TilePaletteProps, cx: Scope<TilePaletteEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let hand = signal(u32::MAX);
            stack().variant(StackVariant::Column)
                .child(
                    label().text(copy::TP_TITLE())
                        .note(Prop::bind(move || SharedString::from(match props.tiles.with(|t| t.get(hand.get() as usize).cloned()) { Some(t) => copy::TP_HAND().replace("{tile}", &t), None => copy::TP_NONE().to_string() })))
                )
                .child(
                    pad_grid().label(copy::TP_TITLE()).pads(props.tiles).banks(props.sets).labels(split(copy::TP_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { TilePaletteVariant::Rubber => PadGridVariant::Rubber, TilePaletteVariant::Ink => PadGridVariant::Ink }))
                        .on_hit(move |e: &PadGridEvent| if let PadGridEvent::Hit(i, _) = e { hand.set(*i); cx.emit(TilePaletteEvent::Pick(*i, 0)) })
                )
        })
    })
}
