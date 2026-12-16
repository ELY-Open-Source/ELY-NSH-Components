//! 1810 PlaceCard: a place found on the map: its photo, name, kind and distance, its stars, a lamp for open or closed, and a key for directions. (compose cd2e5442)

use ely_nsh_base::{CardVariant, RatingVariant, Size, StackVariant, StatusDotVariant, ThumbnailVariant, card, rating, stack, status_dot, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PlaceCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PlaceCardProps {
    /// The place's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// What kind of place it is.
    #[prop(default)]
    pub kind: Prop<SharedString>,
    /// How far, as shown.
    #[prop(default)]
    pub distance: Prop<SharedString>,
    /// Its photo.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Its rating, 0 to 5.
    #[prop(default)]
    pub stars: Prop<u32>,
    /// It is open now.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Rail or ink card.
    #[prop(default)]
    pub variant: Prop<PlaceCardVariant>,
}

/// The looks of [`PlaceCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PlaceCardVariant {
    /// A railed card.
    #[default]
    Rail,
    /// An ink card.
    Ink,
}

/// What a [`PlaceCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PlaceCardEvent {
    /// Directions was pressed.
    Directions,
}

/// a place found on the map: its photo, name, kind and distance, its stars, a lamp for open or closed, and a key for directions.
#[component]
pub fn PlaceCard(props: PlaceCardProps, cx: Scope<PlaceCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let lamp = dynamic(move || if props.open.get() { status_dot().label(copy::PC_OPEN()).variant(StatusDotVariant::Online).into_element() } else { status_dot().label(copy::PC_CLOSED()).variant(StatusDotVariant::Offline).into_element() });
            card().title(props.name).body(props.kind).meta(props.distance).action(copy::PC_DIRECTIONS())
                .variant(Prop::bind(move || match props.variant.get() { PlaceCardVariant::Rail => CardVariant::Rail, PlaceCardVariant::Ink => CardVariant::Ink }))
                .on_action(move || cx.emit(PlaceCardEvent::Directions))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            thumbnail().src(props.src).label(props.name).announce(copy::PC_PHOTO()).variant(ThumbnailVariant::Frame).size(Size::Small)
                        )
                        .child(
                            stack().variant(StackVariant::Column)
                                .child(
                                    rating().label(copy::PC_STARS()).value(props.stars).total(5u32).step(copy::PC_STEP()).format(copy::PC_FORMAT()).size(Size::Small).variant(RatingVariant::Bars)
                                )
                                .child(
                                    lamp
                                )
                        )
                )
        })
    })
}
