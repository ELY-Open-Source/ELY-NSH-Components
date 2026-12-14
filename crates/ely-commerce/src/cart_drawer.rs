//! 0627 CartDrawer: the cart pulled out from the edge: its lines with quantity and amount, each removable, the subtotal and a checkout key at the foot; a counted key opens it. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, DrawerVariant, EmptyStateVariant, IconButtonVariant, IconGlyph, IndicatorVariant, Size, StackVariant, TextVariant, button, drawer, empty_state, icon_button, indicator, number_display, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CartDrawer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CartDrawerProps {
    /// Each line's product.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each line's quantity.
    #[prop(default)]
    pub quantities: Prop<Vec<u32>>,
    /// Each line's unit price.
    #[prop(default)]
    pub prices: Prop<Vec<f64>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// In from the side or up from the bottom.
    #[prop(default)]
    pub variant: Prop<CartDrawerVariant>,
}

/// The looks of [`CartDrawer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CartDrawerVariant {
    /// In from the right.
    #[default]
    Right,
    /// Up from the bottom.
    Bottom,
}

/// What a [`CartDrawer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CartDrawerEvent {
    /// A line was removed.
    #[args(index)]
    Remove(u32),
    /// Checkout was asked for.
    Checkout,
}

/// the cart pulled out from the edge: its lines with quantity and amount, each removable, the subtotal and a checkout key at the foot; a counted key opens it.
#[component]
pub fn CartDrawer(props: CartDrawerProps, cx: Scope<CartDrawerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let open = signal(false);
            let count = move || props.quantities.with(|q| q.iter().sum::<u32>());
            let subtotal = move || props.quantities.with(|q| props.prices.with(|p| q.iter().zip(p).map(|(n, x)| *n as f64 * x).sum::<f64>()));
            let lines = dynamic(move || if props.names.with(|n| n.is_empty()) { empty_state().title(copy::CD_EMPTY()).body(copy::CD_EMPTY_BODY()).variant(EmptyStateVariant::Inline).into_element() } else {
                stack().variant(StackVariant::Column).children(props.names.get().into_iter().enumerate().map(|(i, name)| {
                    let (n, x) = (props.quantities.with(|q| q.get(i).copied().unwrap_or_default()), props.prices.with(|p| p.get(i).copied().unwrap_or_default()));
                    stack().variant(StackVariant::Row)
                        .child(text().text(name.clone()).variant(TextVariant::Body))
                        .child(text().variant(TextVariant::Muted).text(SharedString::from(copy::CD_LINE().replace("{n}", &n.to_string()).replace("{amount}", &format!("{:.2}", n as f64 * x)))))
                        .child(icon_button().glyph(IconGlyph::Trash).variant(IconButtonVariant::Quiet).size(Size::Small).label(SharedString::from(copy::CD_REMOVE().replace("{name}", &name)))
                            .on_press(move || cx.emit(CartDrawerEvent::Remove(i as u32))))
                })).into_element()
            });
            stack().variant(StackVariant::Row)
                .child(
                    button().label(copy::CD_OPEN()).variant(ButtonVariant::Outline).on_press(move || open.set(true))
                )
                .child(
                    indicator().label(copy::CD_COUNT()).count(Prop::bind(count)).max(99).announce(copy::CD_COUNT_SAY()).variant(IndicatorVariant::Count)
                )
                .child(
                    drawer().open(Prop::bind(move || open.get())).title(copy::CD_TITLE()).close(copy::CD_CLOSE()).grabber(copy::CD_GRABBER()).on_close(move || open.set(false))
                        .variant(Prop::bind(move || match props.variant.get() { CartDrawerVariant::Right => DrawerVariant::Right, CartDrawerVariant::Bottom => DrawerVariant::Bottom }))
                        .child(lines)
                        .child(
                            number_display().label(copy::CD_SUBTOTAL()).value(Prop::bind(subtotal)).decimals(2).unit(props.currency)
                        )
                        .child(
                            button().label(copy::CD_CHECKOUT()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || count() == 0)).on_press(move || { open.set(false); cx.emit(CartDrawerEvent::Checkout) })
                        )
                )
        })
    })
}
