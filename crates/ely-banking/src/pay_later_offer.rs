//! 0535 PayLaterOffer: an offer to pay in four: four rings filling a quarter each with the date and amount under, chosen or read about. (compose e926d1c2)

use ely_nsh_base::{CardVariant, LinkVariant, ProgressRingVariant, Size, StackVariant, TextVariant, card, link, progress_ring, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PayLaterOffer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PayLaterOfferProps {
    /// The purchase.
    #[prop(default)]
    pub amount: Prop<f64>,
    /// The four payment dates, as the caller writes them.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Outlined or rail card.
    #[prop(default)]
    pub variant: Prop<PayLaterOfferVariant>,
}

/// The looks of [`PayLaterOffer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PayLaterOfferVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// A card with a rail.
    Rail,
}

/// What a [`PayLaterOffer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PayLaterOfferEvent {
    /// The offer was taken.
    Choose,
    /// More about it was asked for.
    Learn,
}

/// an offer to pay in four: four rings filling a quarter each with the date and amount under, chosen or read about.
#[component]
pub fn PayLaterOffer(props: PayLaterOfferProps, cx: Scope<PayLaterOfferEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let part = move || props.amount.get() / 4.0;
            let rings = dynamic(move || stack().variant(StackVariant::Grid).columns(4).children((0..4usize).map(|i| stack().variant(StackVariant::Center)
                .child(progress_ring().label(props.dates.with(|d| d.get(i).cloned().unwrap_or_default())).value((i + 1) as f64 * 25.0).format(copy::PL_SHARE()).variant(ProgressRingVariant::Segments).size(Size::Small))
                .child(text().text(format!("{:.2} {}", part(), props.currency.get())).variant(TextVariant::Muted))
            )).into_element());
            card().title(copy::PL_TITLE()).action(copy::PL_CHOOSE())
                .body(Prop::bind(move || SharedString::from(copy::PL_BODY().replace("{part}", &format!("{:.2}", part())).replace("{currency}", &props.currency.get()))))
                .variant(Prop::bind(move || match props.variant.get() { PayLaterOfferVariant::Outline => CardVariant::Outline, PayLaterOfferVariant::Rail => CardVariant::Rail }))
                .on_action(move || cx.emit(PayLaterOfferEvent::Choose))
                .child(
                    rings
                )
                .child(
                    link().text(copy::PL_LEARN()).variant(LinkVariant::Inline).on_press(move || cx.emit(PayLaterOfferEvent::Learn))
                )
        })
    })
}
