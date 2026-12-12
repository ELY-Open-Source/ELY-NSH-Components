//! 1644 PoiCategories: what is nearby by kind, a card for each with how many there are. (compose 767835e7)

use ely_base::{CardGridVariant, card_grid};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PoiCategories`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PoiCategoriesProps {
    /// How many of each kind, as shown.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<PoiCategoriesVariant>,
}

/// The looks of [`PoiCategories`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PoiCategoriesVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`PoiCategories`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PoiCategoriesEvent {
    /// A kind was picked.
    #[args(kind)]
    Pick(u32),
}

/// what is nearby by kind, a card for each with how many there are.
#[component]
pub fn PoiCategories(props: PoiCategoriesProps, cx: Scope<PoiCategoriesEvent>) -> impl IntoElement {
    let split = |s: &'static str| s.split(" | ").map(SharedString::from).collect::<Vec<_>>();
    card_grid().label(copy::PC_LABEL).titles(split(copy::PC_KINDS)).meta(props.counts)
        .variant(Prop::bind(move || match props.variant.get() { PoiCategoriesVariant::Grid => CardGridVariant::Grid, PoiCategoriesVariant::Masonry => CardGridVariant::Masonry }))
        .on_select(move |i: &u32| cx.emit(PoiCategoriesEvent::Pick(*i)))
}
