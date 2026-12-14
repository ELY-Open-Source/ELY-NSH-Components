//! 2160 WishlistGame: the wishlist: each wished item with its price and a tag when on sale, a switch to hear about sales, and keys to buy or remove. (compose d6285785)

use ely_nsh_base::{ButtonVariant, HeadingVariant, IconButtonVariant, IconGlyph, Size, StackVariant, SwitchVariant, TagVariant, button, heading, icon_button, label, stack, switch, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WishlistGame`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WishlistGameProps {
    /// The wished items.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// Each one's price.
    #[prop(default)]
    pub prices: Prop<Vec<SharedString>>,
    /// Items on sale.
    #[prop(default)]
    pub sale: Prop<Vec<u32>>,
    /// Whether sale alerts are on.
    #[prop(default)]
    pub alerts: Prop<bool>,
    /// Fill or dot switch.
    #[prop(default)]
    pub variant: Prop<WishlistGameVariant>,
}

/// The looks of [`WishlistGame`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WishlistGameVariant {
    /// A fill switch.
    #[default]
    Fill,
    /// A dot switch.
    Dot,
}

/// What a [`WishlistGame`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WishlistGameEvent {
    /// An item was bought.
    #[args(item)]
    Buy(u32),
    /// An item was removed.
    #[args(item)]
    Remove(u32),
    /// Alerts were turned on or off.
    #[args(alerts)]
    Alerts(bool),
}

/// the wishlist: each wished item with its price and a tag when on sale, a switch to hear about sales, and keys to buy or remove.
#[component]
pub fn WishlistGame(props: WishlistGameProps, cx: Scope<WishlistGameEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.items.get().into_iter().enumerate().map(move |(i, n)| { let k = i as u32;
              let on_sale = props.sale.with(|s| s.contains(&k));
              stack().variant(StackVariant::Row)
                .child(label().text(n).note(props.prices.with(|p| p.get(i).cloned().unwrap_or_default())))
                .child(dynamic(move || on_sale.then(|| tag().label(copy::WG_SALE()).variant(TagVariant::Ink).size(Size::Small))))
                .child(button().label(copy::WG_BUY()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(WishlistGameEvent::Buy(k))))
                .child(icon_button().glyph(IconGlyph::Trash).label(copy::WG_REMOVE()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(WishlistGameEvent::Remove(k))))
                .into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::WG_TITLE()).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || SharedString::from(copy::WG_COUNT().replace("{n}", &props.items.with(|i| i.len()).to_string()))))
                )
                .child(
                    switch().label(copy::WG_ALERTS()).hint(copy::WG_ALERTS_HINT()).checked(props.alerts).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { WishlistGameVariant::Fill => SwitchVariant::Fill, WishlistGameVariant::Dot => SwitchVariant::Dot }))
                        .on_change(move |v: &bool| cx.emit(WishlistGameEvent::Alerts(*v)))
                )
                .child(
                    rows
                )
        })
    })
}
