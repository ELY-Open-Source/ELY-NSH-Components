//! 1816 ListsCollection: the user's lists of places as cards with their counts, and a key to start a new list. (compose cd2e5442)

use ely_nsh_base::{ButtonVariant, CardGridVariant, HeadingVariant, Size, StackVariant, button, card_grid, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ListsCollection`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ListsCollectionProps {
    /// The lists.
    #[prop(default)]
    pub lists: Prop<Vec<SharedString>>,
    /// A line under each: places and who sees it.
    #[prop(default)]
    pub meta: Prop<Vec<SharedString>>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<ListsCollectionVariant>,
}

/// The looks of [`ListsCollection`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ListsCollectionVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`ListsCollection`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ListsCollectionEvent {
    /// A list was picked.
    #[args(list)]
    Open(u32),
    /// New list was pressed.
    New,
}

/// the user's lists of places as cards with their counts, and a key to start a new list.
#[component]
pub fn ListsCollection(props: ListsCollectionProps, cx: Scope<ListsCollectionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::LC_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            button().label(copy::LC_NEW()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(ListsCollectionEvent::New))
                        )
                )
                .child(
                    card_grid().label(copy::LC_LISTS()).titles(props.lists).meta(props.meta)
                        .variant(Prop::bind(move || match props.variant.get() { ListsCollectionVariant::Grid => CardGridVariant::Grid, ListsCollectionVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| cx.emit(ListsCollectionEvent::Open(*i)))
                )
        })
    })
}
