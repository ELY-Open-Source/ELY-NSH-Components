//! 1800 CarRentalSearch: searching rental cars: where to pick up, a switch to return it there, pickup and return date and time, the driver's age, and a key to search. (compose cd2e5442)

use ely_nsh_base::{ButtonVariant, DatePickerVariant, FieldSetVariant, NumberFieldVariant, NumberRange, StackVariant, SwitchVariant, button, date_picker, field_set, number_field, search_field, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CarRentalSearch`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CarRentalSearchProps {
    /// Where to pick up.
    #[prop(default)]
    pub place: Prop<SharedString>,
    /// Return it to the same place.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Pickup, `2026-12-09T09:30`.
    #[prop(default)]
    pub pickup: Prop<SharedString>,
    /// Return, `2026-12-12T09:30`.
    #[prop(default)]
    pub dropoff: Prop<SharedString>,
    /// A framed or railed set.
    #[prop(default)]
    pub variant: Prop<CarRentalSearchVariant>,
}

/// The looks of [`CarRentalSearch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CarRentalSearchVariant {
    /// A frame.
    #[default]
    Frame,
    /// A rail.
    Rail,
}

/// What a [`CarRentalSearch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CarRentalSearchEvent {
    /// Search was pressed with the place.
    #[args(place)]
    Search(String),
}

/// searching rental cars: where to pick up, a switch to return it there, pickup and return date and time, the driver's age, and a key to search.
#[component]
pub fn CarRentalSearch(props: CarRentalSearchProps, cx: Scope<CarRentalSearchEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(props.place.get_untracked().to_string());
            effect(move || at.set(props.place.get().to_string()));
            field_set().legend(copy::CS_TITLE()).note(copy::CS_NOTE())
                .variant(Prop::bind(move || match props.variant.get() { CarRentalSearchVariant::Frame => FieldSetVariant::Frame, CarRentalSearchVariant::Rail => FieldSetVariant::Rail }))
                .child(
                    search_field().label(copy::CS_PLACE()).value(props.place).placeholder(copy::CS_PLACE_HINT()).clear(copy::CS_CLEAR()).on_change(move |v: &String| at.set(v.clone()))
                )
                .child(
                    switch().label(copy::CS_SAME()).on(copy::CS_ON()).off(copy::CS_OFF()).checked(props.checked).variant(SwitchVariant::Fill)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            date_picker().label(copy::CS_PICKUP()).value(props.pickup).keys(split(copy::CS_KEYS())).weekdays(split(copy::CS_WEEKDAYS())).months(split(copy::CS_MONTHS())).variant(DatePickerVariant::Time)
                        )
                        .child(
                            date_picker().label(copy::CS_DROPOFF()).value(props.dropoff).keys(split(copy::CS_KEYS())).weekdays(split(copy::CS_WEEKDAYS())).months(split(copy::CS_MONTHS())).variant(DatePickerVariant::Time)
                        )
                )
                .child(
                    number_field().label(copy::CS_AGE()).hint(copy::CS_AGE_HINT()).value(30.0).range(NumberRange::new(18.0, 99.0, 1.0)).units(split(copy::CS_YEARS())).variant(NumberFieldVariant::Unit)
                )
                .child(
                    button().label(copy::CS_SEARCH()).variant(ButtonVariant::Primary).on_press(move || cx.emit(CarRentalSearchEvent::Search(at.get_untracked())))
                )
        })
    })
}
