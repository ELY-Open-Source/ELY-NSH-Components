//! 1735 DriverArrivingCard: the driver on the way: a countdown to the pickup, the driver and car in a line, and keys to message or call. (compose cd2e5442)

use ely_nsh_base::{ButtonGroupVariant, CardVariant, CountdownVariant, button_group, card, countdown};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DriverArrivingCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DriverArrivingCardProps {
    /// When the driver arrives, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub arrives: Prop<f64>,
    /// The driver's name.
    #[prop(default)]
    pub driver: Prop<SharedString>,
    /// The car and its colour.
    #[prop(default)]
    pub car: Prop<SharedString>,
    /// The number plate.
    #[prop(default)]
    pub plate: Prop<SharedString>,
    /// Keycap or inline countdown.
    #[prop(default)]
    pub variant: Prop<DriverArrivingCardVariant>,
}

/// The looks of [`DriverArrivingCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DriverArrivingCardVariant {
    /// A keycap countdown.
    #[default]
    Keys,
    /// An inline countdown.
    Inline,
}

/// What a [`DriverArrivingCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DriverArrivingCardEvent {
    /// 0 message, 1 call.
    #[args(way)]
    Contact(u32),
}

/// the driver on the way: a countdown to the pickup, the driver and car in a line, and keys to message or call.
#[component]
pub fn DriverArrivingCard(props: DriverArrivingCardProps, cx: Scope<DriverArrivingCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(copy::DA_TITLE()).body(Prop::bind(move || SharedString::from(format!("{} · {}", props.driver.get(), props.car.get())))).meta(props.plate).variant(CardVariant::Rail)
                .child(
                    countdown().label(copy::DA_IN()).target(props.arrives).units(split(copy::DA_UNITS())).done(copy::DA_HERE())
                        .variant(Prop::bind(move || match props.variant.get() { DriverArrivingCardVariant::Keys => CountdownVariant::Segments, DriverArrivingCardVariant::Inline => CountdownVariant::Inline }))
                )
                .child(
                    button_group().label(copy::DA_CONTACT()).items(split(copy::DA_KEYS())).variant(ButtonGroupVariant::Outline).on_press(move |i: &u32| cx.emit(DriverArrivingCardEvent::Contact(*i)))
                )
        })
    })
}
