//! 1777 CarShareBooking: booking a shared car: the cars free nearby as cards, the pickup and return dates, the price, and a key to book. (compose f117ead0)

use ely_nsh_base::{ButtonVariant, CardGridVariant, DatePickerVariant, StackVariant, TextVariant, button, card_grid, date_picker, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CarShareBooking`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CarShareBookingProps {
    /// The cars free nearby.
    #[prop(default)]
    pub cars: Prop<Vec<SharedString>>,
    /// A line under each car: where and the price.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Pickup and return, `start/end`.
    #[prop(default)]
    pub dates: Prop<SharedString>,
    /// The total, as shown.
    #[prop(default)]
    pub price: Prop<SharedString>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<CarShareBookingVariant>,
}

/// The looks of [`CarShareBooking`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CarShareBookingVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`CarShareBooking`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CarShareBookingEvent {
    /// A car was picked.
    #[args(car)]
    Car(u32),
    /// Book was pressed with the dates.
    #[args(dates)]
    Book(String),
}

/// booking a shared car: the cars free nearby as cards, the pickup and return dates, the price, and a key to book.
#[component]
pub fn CarShareBooking(props: CarShareBookingProps, cx: Scope<CarShareBookingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let when = signal(props.dates.get_untracked().to_string());
            effect(move || when.set(props.dates.get().to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    card_grid().label(copy::CB_CARS()).titles(props.cars).meta(props.details)
                        .variant(Prop::bind(move || match props.variant.get() { CarShareBookingVariant::Grid => CardGridVariant::Grid, CarShareBookingVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| cx.emit(CarShareBookingEvent::Car(*i)))
                )
                .child(
                    date_picker().label(copy::CB_WHEN()).value(props.dates).keys(split(copy::CB_KEYS())).weekdays(split(copy::CB_WEEKDAYS())).months(split(copy::CB_MONTHS())).variant(DatePickerVariant::Range)
                        .on_change(move |v: &String| when.set(v.clone()))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text().text(Prop::bind(move || SharedString::from(copy::CB_TOTAL().replace("{price}", &props.price.get())))).variant(TextVariant::Body)
                        )
                        .child(
                            button().label(copy::CB_BOOK()).variant(ButtonVariant::Primary).on_press(move || cx.emit(CarShareBookingEvent::Book(when.get_untracked())))
                        )
                )
        })
    })
}
