//! 0589 ProductCard: a product as a card: its photo square, the name, the price with the old price struck beside it, the stars, and an add key. (compose bb3b4726)

use ely_nsh_base::{CardVariant, ImageVariant, RatingVariant, Size, StackVariant, TextVariant, card, image, rating, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProductCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProductCardProps {
    /// The product name.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The photo.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The price, as the caller writes it.
    #[prop(default)]
    pub price: Prop<SharedString>,
    /// The price before the markdown; empty hides it.
    #[prop(default)]
    pub was: Prop<SharedString>,
    /// The rating out of five.
    #[prop(default)]
    pub stars: Prop<u32>,
    /// Outlined or railed card.
    #[prop(default)]
    pub variant: Prop<ProductCardVariant>,
}

/// The looks of [`ProductCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProductCardVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// A card with a rail.
    Rail,
}

/// What a [`ProductCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProductCardEvent {
    /// The add key was pressed.
    Add,
}

/// a product as a card: its photo square, the name, the price with the old price struck beside it, the stars, and an add key.
#[component]
pub fn ProductCard(props: ProductCardProps, cx: Scope<ProductCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let was = dynamic(move || if props.was.with(|w| w.is_empty()) { stack().into_element() } else {
                text().variant(TextVariant::Muted).text(SharedString::from(copy::PC_WAS().replace("{price}", &props.was.get()))).into_element()
            });
            card().title(props.title).action(copy::PC_ADD()).on_action(move || cx.emit(ProductCardEvent::Add))
                .variant(Prop::bind(move || match props.variant.get() { ProductCardVariant::Outline => CardVariant::Outline, ProductCardVariant::Rail => CardVariant::Rail }))
                .child(
                    image().src(props.src).alt(props.title).ratio(1.0).fallback(copy::PC_NO_PHOTO()).variant(ImageVariant::Plate)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text().text(props.price).variant(TextVariant::Body)
                        )
                        .child(
                            was
                        )
                )
                .child(
                    rating().label(copy::PC_STARS()).value(props.stars).total(5).format(copy::PC_STARS_OF()).variant(RatingVariant::Bars).size(Size::Small).disabled(true)
                )
        })
    })
}
