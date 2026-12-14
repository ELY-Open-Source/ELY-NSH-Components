//! 2038 PayPerView: buying one show: the poster in a drafting frame, what it is and when it starts, the count to the start, the price and a buy key. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, CountdownVariant, FrameVariant, HeadingVariant, ImageVariant, Size, StackVariant, button, countdown, frame, heading, image, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PayPerView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PayPerViewProps {
    /// The poster.
    #[prop(default)]
    pub poster: Prop<SharedString>,
    /// The show.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// When it starts, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub starts: Prop<f64>,
    /// The price.
    #[prop(default)]
    pub price: Prop<SharedString>,
    /// Brackets or a ruler.
    #[prop(default)]
    pub variant: Prop<PayPerViewVariant>,
}

/// The looks of [`PayPerView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PayPerViewVariant {
    /// Brackets.
    #[default]
    Bracket,
    /// A ruler.
    Ruler,
}

/// What a [`PayPerView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PayPerViewEvent {
    /// The buy key was pressed.
    Buy,
}

/// buying one show: the poster in a drafting frame, what it is and when it starts, the count to the start, the price and a buy key.
#[component]
pub fn PayPerView(props: PayPerViewProps, cx: Scope<PayPerViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            frame().tag(copy::PV_TAG())
                .variant(Prop::bind(move || match props.variant.get() { PayPerViewVariant::Bracket => FrameVariant::Bracket, PayPerViewVariant::Ruler => FrameVariant::Ruler }))
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            image().src(props.poster).alt(props.title).fallback(copy::PV_MISSING()).ratio(1.78).variant(ImageVariant::Bleed)
                        )
                        .child(
                            heading().text(props.title).variant(HeadingVariant::Title)
                        )
                        .child(
                            countdown().label(copy::PV_STARTS()).target(props.starts).units(split(copy::PV_UNITS())).done(copy::PV_LIVE()).variant(CountdownVariant::Segments).size(Size::Small)
                        )
                        .child(
                            button().variant(ButtonVariant::Primary).label(Prop::bind(move || SharedString::from(copy::PV_BUY().replace("{price}", &props.price.get())))).on_press(move || cx.emit(PayPerViewEvent::Buy))
                        )
                )
        })
    })
}
