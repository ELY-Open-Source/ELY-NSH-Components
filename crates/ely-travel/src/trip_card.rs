//! 1825 TripCard: one trip at a glance: a picture of the place, its name and dates, the time until it starts, and who is going. (compose cd2e5442)

use ely_nsh_base::{AvatarGroupVariant, CardVariant, CountdownVariant, ImageVariant, StackVariant, avatar_group, card, countdown, image, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TripCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TripCardProps {
    /// A picture of the place.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Where the trip goes.
    #[prop(default)]
    pub place: Prop<SharedString>,
    /// The dates, as shown.
    #[prop(default)]
    pub dates: Prop<SharedString>,
    /// When it starts, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub starts: Prop<f64>,
    /// Who is going.
    #[prop(default)]
    pub people: Prop<Vec<SharedString>>,
    /// A framed or bleeding picture.
    #[prop(default)]
    pub variant: Prop<TripCardVariant>,
}

/// The looks of [`TripCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TripCardVariant {
    /// A framed picture.
    #[default]
    Frame,
    /// A bleeding picture.
    Bleed,
}

/// What a [`TripCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TripCardEvent {
    /// Open was pressed.
    Open,
}

/// one trip at a glance: a picture of the place, its name and dates, the time until it starts, and who is going.
#[component]
pub fn TripCard(props: TripCardProps, cx: Scope<TripCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.place).body(props.dates).action(copy::TI_OPEN()).variant(CardVariant::Outline)
                .on_action(move || cx.emit(TripCardEvent::Open))
                .child(
                    image().src(props.src).alt(props.place).fallback(copy::TI_NO_PICTURE()).ratio(2.0)
                        .variant(Prop::bind(move || match props.variant.get() { TripCardVariant::Frame => ImageVariant::Frame, TripCardVariant::Bleed => ImageVariant::Bleed }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            countdown().label(copy::TI_IN()).target(props.starts).units(split(copy::TI_UNITS())).done(copy::TI_NOW()).variant(CountdownVariant::Inline)
                        )
                        .child(
                            avatar_group().names(props.people).label(copy::TI_GOING()).max(3u32).overflow(copy::TI_MORE()).more(copy::TI_ALL()).variant(AvatarGroupVariant::Stack)
                        )
                )
        })
    })
}
