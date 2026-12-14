//! 0628 CartLineItem: one line of the cart: the product's thumbnail, name and options, the quantity stepped in place, the line amount kept in step and a remove key. (compose bb3b4726)

use ely_nsh_base::{IconButtonVariant, IconGlyph, NumberFieldVariant, NumberRange, Size, StackVariant, TextVariant, ThumbnailVariant, icon_button, number_display, number_field, stack, text, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CartLineItem`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CartLineItemProps {
    /// The product.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The options picked, as the caller writes them.
    #[prop(default)]
    pub detail: Prop<SharedString>,
    /// The thumbnail.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The unit price.
    #[prop(default)]
    pub price: Prop<f64>,
    /// The quantity.
    #[prop(default)]
    pub quantity: Prop<u32>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// A framed or film thumbnail.
    #[prop(default)]
    pub variant: Prop<CartLineItemVariant>,
}

/// The looks of [`CartLineItem`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CartLineItemVariant {
    /// A framed thumbnail.
    #[default]
    Frame,
    /// A film thumbnail.
    Film,
}

/// What a [`CartLineItem`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CartLineItemEvent {
    /// The quantity changed.
    #[args(quantity)]
    Quantity(u32),
    /// The line was removed.
    Remove,
}

/// one line of the cart: the product's thumbnail, name and options, the quantity stepped in place, the line amount kept in step and a remove key.
#[component]
pub fn CartLineItem(props: CartLineItemProps, cx: Scope<CartLineItemEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let n = signal(1u32);
            effect(move || n.set(props.quantity.get()));
            stack().variant(StackVariant::Row)
                .child(
                    thumbnail().src(props.src).label(props.name).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { CartLineItemVariant::Frame => ThumbnailVariant::Frame, CartLineItemVariant::Film => ThumbnailVariant::Film }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            text().text(props.name).variant(TextVariant::Body)
                        )
                        .child(
                            text().text(props.detail).variant(TextVariant::Muted)
                        )
                )
                .child(
                    number_field().label(copy::CI_QTY()).value(Prop::bind(move || n.get() as f64)).range(NumberRange::new(1.0, 99.0, 1.0)).variant(NumberFieldVariant::Stepper).size(Size::Small)
                        .on_change(move |x: &f64| { n.set(*x as u32); cx.emit(CartLineItemEvent::Quantity(*x as u32)) })
                )
                .child(
                    number_display().label(copy::CI_AMOUNT()).value(Prop::bind(move || n.get() as f64 * props.price.get())).decimals(2).unit(props.currency)
                )
                .child(
                    icon_button().glyph(IconGlyph::Trash).label(copy::CI_REMOVE()).variant(IconButtonVariant::Quiet).on_press(move || cx.emit(CartLineItemEvent::Remove))
                )
        })
    })
}
