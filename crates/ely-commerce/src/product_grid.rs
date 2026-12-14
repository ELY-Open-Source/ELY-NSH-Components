//! 0590 ProductGrid: products as photo tiles with name and price that fold to as many columns as the width holds; a tile opens its product. (compose bb3b4726)

use ely_nsh_base::{HeadingVariant, StackVariant, TextVariant, ThumbnailVariant, heading, stack, text, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProductGrid`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProductGridProps {
    /// Each product's name.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each product's photo.
    #[prop(default)]
    pub photos: Prop<Vec<SharedString>>,
    /// Each product's price.
    #[prop(default)]
    pub prices: Prop<Vec<SharedString>>,
    /// Framed or bled photos.
    #[prop(default)]
    pub variant: Prop<ProductGridVariant>,
}

/// The looks of [`ProductGrid`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProductGridVariant {
    /// Framed photos.
    #[default]
    Frame,
    /// Photos to the tile edge.
    Bleed,
}

/// What a [`ProductGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProductGridEvent {
    /// A product was opened.
    #[args(index)]
    Open(u32),
}

/// products as photo tiles with name and price that fold to as many columns as the width holds; a tile opens its product.
#[component]
pub fn ProductGrid(props: ProductGridProps, cx: Scope<ProductGridEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let tiles = dynamic(move || {
                stack().variant(StackVariant::Fold).children(props.titles.get().into_iter().enumerate().map(|(i, title)| {
                    stack().variant(StackVariant::Column)
                        .child(thumbnail().src(props.photos.with(|v| v.get(i).cloned().unwrap_or_default())).label(title.clone()).announce(copy::PG_OPEN())
                            .variant(match props.variant.get() { ProductGridVariant::Frame => ThumbnailVariant::Frame, ProductGridVariant::Bleed => ThumbnailVariant::Film })
                            .on_press(move || cx.emit(ProductGridEvent::Open(i as u32))))
                        .child(text().text(title).variant(TextVariant::Body))
                        .child(text().text(props.prices.with(|v| v.get(i).cloned().unwrap_or_default())).variant(TextVariant::Muted))
                })).into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::PG_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    tiles
                )
        })
    })
}
