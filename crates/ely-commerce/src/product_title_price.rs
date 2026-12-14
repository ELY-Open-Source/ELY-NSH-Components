//! 0592 ProductTitlePrice: the top of a product page: brand, name, stars with the review count as a link, the price large and a cut badge when it is marked down. (compose bb3b4726)

use ely_nsh_base::{BadgeVariant, HeadingVariant, RatingVariant, Size, StackVariant, TextVariant, badge, heading, link, number_display, rating, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProductTitlePrice`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProductTitlePriceProps {
    /// The brand.
    #[prop(default)]
    pub brand: Prop<SharedString>,
    /// The product name.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The price now.
    #[prop(default)]
    pub price: Prop<f64>,
    /// The price before the markdown; at or under the price hides the cut.
    #[prop(default)]
    pub was: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// The rating out of five.
    #[prop(default)]
    pub stars: Prop<u32>,
    /// How many reviews there are.
    #[prop(default)]
    pub reviews: Prop<u32>,
    /// Title or display heading.
    #[prop(default)]
    pub variant: Prop<ProductTitlePriceVariant>,
}

/// The looks of [`ProductTitlePrice`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProductTitlePriceVariant {
    /// A title heading.
    #[default]
    Title,
    /// A display heading.
    Display,
}

/// What a [`ProductTitlePrice`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProductTitlePriceEvent {
    /// The review count was pressed.
    Reviews,
}

/// the top of a product page: brand, name, stars with the review count as a link, the price large and a cut badge when it is marked down.
#[component]
pub fn ProductTitlePrice(props: ProductTitlePriceProps, cx: Scope<ProductTitlePriceEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let cut = dynamic(move || {
                let (price, was) = (props.price.get(), props.was.get());
                if was <= price { return stack().into_element(); }
                stack().variant(StackVariant::Row)
                    .child(badge().label(SharedString::from(copy::TP_OFF().replace("{pct}", &format!("{:.0}", (1.0 - price / was) * 100.0)))).variant(BadgeVariant::Accent))
                    .child(text().variant(TextVariant::Muted).text(SharedString::from(copy::TP_WAS().replace("{price}", &format!("{was:.2}")))))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    text().text(props.brand).variant(TextVariant::Muted)
                )
                .child(
                    heading().text(props.title)
                        .variant(Prop::bind(move || match props.variant.get() { ProductTitlePriceVariant::Title => HeadingVariant::Title, ProductTitlePriceVariant::Display => HeadingVariant::Display }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            rating().label(copy::TP_STARS()).value(props.stars).total(5).format(copy::TP_STARS_OF()).variant(RatingVariant::Bars).size(Size::Small).disabled(true)
                        )
                        .child(
                            link().text(Prop::bind(move || SharedString::from(copy::TP_REVIEWS().replace("{n}", &props.reviews.get().to_string())))).on_press(move || cx.emit(ProductTitlePriceEvent::Reviews))
                        )
                )
                .child(
                    number_display().label(copy::TP_PRICE()).value(props.price).decimals(2).unit(props.currency).size(Size::Large)
                )
                .child(
                    cut
                )
        })
    })
}
