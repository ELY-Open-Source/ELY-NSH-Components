//! 0618 CollectionRow: a themed collection as a row of product cards that scrolls sideways, its name and a view-all link above. (compose bb3b4726)

use ely_nsh_base::{CardVariant, HeadingVariant, ImageVariant, ScrollAreaVariant, StackVariant, card, heading, image, link, scroll_area, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CollectionRow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CollectionRowProps {
    /// The collection's name.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Each product's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each product's photo.
    #[prop(default)]
    pub photos: Prop<Vec<SharedString>>,
    /// Each product's price.
    #[prop(default)]
    pub prices: Prop<Vec<SharedString>>,
    /// Outlined or railed cards.
    #[prop(default)]
    pub variant: Prop<CollectionRowVariant>,
}

/// The looks of [`CollectionRow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CollectionRowVariant {
    /// Outlined cards.
    #[default]
    Outline,
    /// Railed cards.
    Rail,
}

/// What a [`CollectionRow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CollectionRowEvent {
    /// A product was opened.
    #[args(index)]
    Open(u32),
    /// The whole collection was asked for.
    All,
}

/// a themed collection as a row of product cards that scrolls sideways, its name and a view-all link above.
#[component]
pub fn CollectionRow(props: CollectionRowProps, cx: Scope<CollectionRowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let row = dynamic(move || stack().variant(StackVariant::Row).children(props.names.get().into_iter().enumerate().map(|(i, name)| {
                card().title(name).meta(props.prices.with(|p| p.get(i).cloned().unwrap_or_default())).action(copy::CR_VIEW())
                    .variant(match props.variant.get() { CollectionRowVariant::Outline => CardVariant::Outline, CollectionRowVariant::Rail => CardVariant::Rail })
                    .on_action(move || cx.emit(CollectionRowEvent::Open(i as u32)))
                    .child(image().src(props.photos.with(|p| p.get(i).cloned().unwrap_or_default())).ratio(1.0).fallback(copy::CR_NO_PHOTO()).variant(ImageVariant::Plate))
            })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.title).variant(HeadingVariant::Section)
                        )
                        .child(
                            link().text(copy::CR_ALL()).on_press(move || cx.emit(CollectionRowEvent::All))
                        )
                )
                .child(
                    scroll_area().label(props.title).variant(ScrollAreaVariant::Rail)
                        .child(row)
                )
        })
    })
}
