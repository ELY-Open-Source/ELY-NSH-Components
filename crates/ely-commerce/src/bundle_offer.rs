//! 0602 BundleOffer: a product sold with its add-ons: each ticked in or out, the bundle price and the saving worked out as the ticks change, added in one go. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, PanelVariant, Size, TextVariant, button, checkbox_group, number_display, panel, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BundleOffer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BundleOfferProps {
    /// The product and its add-ons.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// Each one's price.
    #[prop(default)]
    pub prices: Prop<Vec<f64>>,
    /// The bundle's cut, as a fraction.
    #[prop(default)]
    pub discount: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Rows or cards.
    #[prop(default)]
    pub variant: Prop<BundleOfferVariant>,
}

/// The looks of [`BundleOffer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BundleOfferVariant {
    /// Items in rows.
    #[default]
    List,
    /// Items as cards.
    Card,
}

/// What a [`BundleOffer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BundleOfferEvent {
    /// The ticked items were added.
    #[args(items)]
    Add(Vec<String>),
}

/// a product sold with its add-ons: each ticked in or out, the bundle price and the saving worked out as the ticks change, added in one go.
#[component]
pub fn BundleOffer(props: BundleOfferProps, cx: Scope<BundleOfferEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let chosen = signal(Vec::<SharedString>::new());
            effect(move || chosen.set(props.items.get()));
            let sum = move || { let picked = chosen.get(); props.items.with(|items| props.prices.with(|p| items.iter().zip(p).filter(|(n, _)| picked.contains(n)).map(|(_, x)| *x).sum::<f64>())) };
            let cut = move || if chosen.with(|c| c.len()) > 1 { props.discount.get() } else { 0.0 };
            panel().title(copy::BO_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    checkbox_group().label(copy::BO_PICK()).items(props.items).value(Prop::bind(move || chosen.get()))
                        .meta(Prop::bind(move || props.prices.with(|p| p.iter().map(|x| SharedString::from(format!("{x:.2}"))).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { BundleOfferVariant::List => CheckboxGroupVariant::List, BundleOfferVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| chosen.set(v.iter().map(|s| SharedString::from(s.clone())).collect()))
                )
                .child(
                    number_display().label(copy::BO_TOTAL()).value(Prop::bind(move || sum() * (1.0 - cut()))).decimals(2).unit(props.currency).size(Size::Large)
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::BO_SAVE().replace("{amount}", &format!("{:.2}", sum() * cut())))))
                )
                .child(
                    button().label(copy::BO_ADD()).variant(ButtonVariant::Primary).on_press(move || cx.emit(BundleOfferEvent::Add(chosen.get().iter().map(|s| s.to_string()).collect())))
                )
        })
    })
}
