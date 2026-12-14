//! 0643 CrossSellRow: products often bought with what is in the cart, each a small thumbnail with its price and a plus key, a count of how many were added. (compose bb3b4726)

use ely_nsh_base::{HeadingVariant, IconButtonVariant, IconGlyph, Size, StackVariant, TextVariant, ThumbnailVariant, heading, icon_button, stack, text, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CrossSellRow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CrossSellRowProps {
    /// Each product.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each product's photo.
    #[prop(default)]
    pub photos: Prop<Vec<SharedString>>,
    /// Each product's price.
    #[prop(default)]
    pub prices: Prop<Vec<SharedString>>,
    /// Framed or film thumbnails.
    #[prop(default)]
    pub variant: Prop<CrossSellRowVariant>,
}

/// The looks of [`CrossSellRow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CrossSellRowVariant {
    /// Framed thumbnails.
    #[default]
    Frame,
    /// Film thumbnails.
    Film,
}

/// What a [`CrossSellRow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CrossSellRowEvent {
    /// A product was added to the cart.
    #[args(index)]
    Add(u32),
}

/// products often bought with what is in the cart, each a small thumbnail with its price and a plus key, a count of how many were added.
#[component]
pub fn CrossSellRow(props: CrossSellRowProps, cx: Scope<CrossSellRowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let added = signal(Vec::<u32>::new());
            let items = dynamic(move || stack().variant(StackVariant::Fold).children(props.names.get().into_iter().enumerate().map(|(i, name)| {
                let done = added.with(|a| a.contains(&(i as u32)));
                stack().variant(StackVariant::Row)
                    .child(thumbnail().src(props.photos.with(|p| p.get(i).cloned().unwrap_or_default())).label(name.clone()).size(Size::Small)
                        .variant(match props.variant.get() { CrossSellRowVariant::Frame => ThumbnailVariant::Frame, CrossSellRowVariant::Film => ThumbnailVariant::Film }))
                    .child(text().text(name.clone()).variant(TextVariant::Body))
                    .child(text().text(props.prices.with(|p| p.get(i).cloned().unwrap_or_default())).variant(TextVariant::Muted))
                    .child(icon_button().glyph(if done { IconGlyph::Check } else { IconGlyph::Plus }).disabled(done).variant(IconButtonVariant::Outline).size(Size::Small)
                        .label(SharedString::from(copy::XS_ADD().replace("{name}", &name)))
                        .on_press(move || { added.update(|a| a.push(i as u32)); cx.emit(CrossSellRowEvent::Add(i as u32)) }))
            })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::XS_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::XS_ADDED().replace("{n}", &added.with(|a| a.len()).to_string()))))
                        )
                )
                .child(
                    items
                )
        })
    })
}
