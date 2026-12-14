//! 2147 StoreFront: the in-game store: featured offers swiping across the top, the categories with how many items each holds, the items in the chosen one with their prices, and the coin held. (compose d6285785)

use ely_nsh_base::{CardGridVariant, CarouselVariant, HeadingVariant, NumberDisplayVariant, StackVariant, card_grid, carousel, heading, number_display, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StoreFront`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StoreFrontProps {
    /// The featured offers' pictures.
    #[prop(default)]
    pub banners: Prop<Vec<SharedString>>,
    /// Each featured offer's line.
    #[prop(default)]
    pub headlines: Prop<Vec<SharedString>>,
    /// The items in the chosen category.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// Each item's price.
    #[prop(default)]
    pub prices: Prop<Vec<SharedString>>,
    /// The coin held.
    #[prop(default)]
    pub coin: Prop<f64>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<StoreFrontVariant>,
}

/// The looks of [`StoreFront`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StoreFrontVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`StoreFront`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StoreFrontEvent {
    /// The category changed.
    #[args(category)]
    Category(u32),
    /// An item was opened.
    #[args(item)]
    Open(u32),
}

/// the in-game store: featured offers swiping across the top, the categories with how many items each holds, the items in the chosen one with their prices, and the coin held.
#[component]
pub fn StoreFront(props: StoreFrontProps, cx: Scope<StoreFrontEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let cat = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::SF_TITLE()).variant(HeadingVariant::Title)
                        )
                        .child(
                            number_display().label(copy::SF_COIN()).value(props.coin).decimals(0u32).variant(NumberDisplayVariant::Plain)
                        )
                )
                .child(
                    carousel().label(copy::SF_FEATURED()).images(props.banners).captions(props.headlines).labels(split(copy::SF_KEYS())).variant(CarouselVariant::Peek)
                )
                .child(
                    segmented_nav().label(copy::SF_CATEGORIES()).items(split(copy::SF_CATEGORY_NAMES())).current(Prop::bind(move || cat.get())).on_change(move |i: &u32| { cat.set(*i); cx.emit(StoreFrontEvent::Category(*i)) })
                )
                .child(
                    card_grid().label(copy::SF_ITEMS()).titles(props.items).meta(props.prices)
                        .variant(Prop::bind(move || match props.variant.get() { StoreFrontVariant::Grid => CardGridVariant::Grid, StoreFrontVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| cx.emit(StoreFrontEvent::Open(*i)))
                )
        })
    })
}
