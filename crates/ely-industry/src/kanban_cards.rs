//! 2240 KanbanCards: kanban cards for pull: each part's card with its bin quantity, how many bins stand empty, and a card to pull. (compose 0b56c0d9)

use ely_nsh_base::{CardGridVariant, HeadingVariant, IndicatorVariant, Size, StackVariant, card_grid, heading, indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`KanbanCards`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct KanbanCardsProps {
    /// Each part.
    #[prop(default)]
    pub parts: Prop<Vec<SharedString>>,
    /// Each card's bin and quantity.
    #[prop(default)]
    pub bins: Prop<Vec<SharedString>>,
    /// Bins standing empty.
    #[prop(default)]
    pub empty: Prop<u32>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<KanbanCardsVariant>,
}

/// The looks of [`KanbanCards`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum KanbanCardsVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`KanbanCards`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KanbanCardsEvent {
    /// A card was pulled.
    #[args(card)]
    Pull(u32),
}

/// kanban cards for pull: each part's card with its bin quantity, how many bins stand empty, and a card to pull.
#[component]
pub fn KanbanCards(props: KanbanCardsProps, cx: Scope<KanbanCardsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::KC_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            indicator().label(copy::KC_EMPTY()).count(props.empty).max(99u32).announce(copy::KC_EMPTY_COUNT()).variant(IndicatorVariant::Count).size(Size::Small)
                        )
                )
                .child(
                    card_grid().label(copy::KC_TITLE()).titles(props.parts).meta(props.bins)
                        .variant(Prop::bind(move || match props.variant.get() { KanbanCardsVariant::Grid => CardGridVariant::Grid, KanbanCardsVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| cx.emit(KanbanCardsEvent::Pull(*i)))
                )
        })
    })
}
