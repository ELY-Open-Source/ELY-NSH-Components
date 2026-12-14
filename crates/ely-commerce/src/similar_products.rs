//! 0604 SimilarProducts: products like this one as a grid of cards with their prices, and a link to see the whole range. (compose bb3b4726)

use ely_nsh_base::{CardGridVariant, HeadingVariant, StackVariant, card_grid, heading, link, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SimilarProducts`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SimilarProductsProps {
    /// Each product's name.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each product's price.
    #[prop(default)]
    pub prices: Prop<Vec<SharedString>>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<SimilarProductsVariant>,
}

/// The looks of [`SimilarProducts`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SimilarProductsVariant {
    /// Cards in a grid.
    #[default]
    Grid,
    /// Cards in masonry.
    Masonry,
}

/// What a [`SimilarProducts`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SimilarProductsEvent {
    /// A product was picked.
    #[args(index)]
    Select(u32),
    /// The whole range was asked for.
    All,
}

/// products like this one as a grid of cards with their prices, and a link to see the whole range.
#[component]
pub fn SimilarProducts(props: SimilarProductsProps, cx: Scope<SimilarProductsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::SP_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            link().text(copy::SP_ALL()).on_press(move || cx.emit(SimilarProductsEvent::All))
                        )
                )
                .child(
                    card_grid().label(copy::SP_TITLE()).titles(props.titles).meta(props.prices)
                        .variant(Prop::bind(move || match props.variant.get() { SimilarProductsVariant::Grid => CardGridVariant::Grid, SimilarProductsVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| cx.emit(SimilarProductsEvent::Select(*i)))
                )
        })
    })
}
