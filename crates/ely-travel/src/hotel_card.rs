//! 1794 HotelCard: one hotel: its photos to swipe, the name, area and price a night, its stars, and a key to see the rooms. (compose cd2e5442)

use ely_nsh_base::{CardVariant, CarouselVariant, RatingVariant, Size, card, carousel, rating};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HotelCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HotelCardProps {
    /// The photos.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// The hotel's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The area and distance to the centre.
    #[prop(default)]
    pub area: Prop<SharedString>,
    /// The price a night, as shown.
    #[prop(default)]
    pub price: Prop<SharedString>,
    /// Its stars, 1 to 5.
    #[prop(default)]
    pub stars: Prop<u32>,
    /// Full or peeking slides.
    #[prop(default)]
    pub variant: Prop<HotelCardVariant>,
}

/// The looks of [`HotelCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HotelCardVariant {
    /// Full slides.
    #[default]
    Full,
    /// Peeking slides.
    Peek,
}

/// What a [`HotelCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HotelCardEvent {
    /// See rooms was pressed.
    View,
}

/// one hotel: its photos to swipe, the name, area and price a night, its stars, and a key to see the rooms.
#[component]
pub fn HotelCard(props: HotelCardProps, cx: Scope<HotelCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.name).body(props.area).meta(props.price).action(copy::HC_VIEW()).variant(CardVariant::Outline)
                .on_action(move || cx.emit(HotelCardEvent::View))
                .child(
                    carousel().label(copy::HC_PHOTOS()).images(props.images).labels(split(copy::HC_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { HotelCardVariant::Full => CarouselVariant::Full, HotelCardVariant::Peek => CarouselVariant::Peek }))
                )
                .child(
                    rating().label(copy::HC_STARS()).value(props.stars).total(5u32).step(copy::HC_STEP()).format(copy::HC_FORMAT()).size(Size::Small).variant(RatingVariant::Pads)
                )
        })
    })
}
