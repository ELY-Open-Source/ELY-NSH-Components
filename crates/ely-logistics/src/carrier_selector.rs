//! 0768 CarrierSelector: choosing the carrier for a load: each as a card with price and transit, the chosen one's on-time score as bars, booked with a key. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, RadioGroupVariant, RatingVariant, StackVariant, button, radio_group, rating, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CarrierSelector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CarrierSelectorProps {
    /// The carriers.
    #[prop(default)]
    pub carriers: Prop<Vec<SharedString>>,
    /// Each one's price and transit days.
    #[prop(default)]
    pub offers: Prop<Vec<SharedString>>,
    /// Each one's on-time score out of 5.
    #[prop(default)]
    pub scores: Prop<Vec<u32>>,
    /// Rows or cards.
    #[prop(default)]
    pub variant: Prop<CarrierSelectorVariant>,
}

/// The looks of [`CarrierSelector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CarrierSelectorVariant {
    /// Rows.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`CarrierSelector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CarrierSelectorEvent {
    /// The carrier was booked.
    #[args(carrier)]
    Book(u32),
}

/// choosing the carrier for a load: each as a card with price and transit, the chosen one's on-time score as bars, booked with a key.
#[component]
pub fn CarrierSelector(props: CarrierSelectorProps, cx: Scope<CarrierSelectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pick = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::CR_LABEL()).items(props.carriers).hints(props.offers).value(Prop::bind(move || pick.get())).on_change(move |i: &u32| pick.set(*i))
                        .variant(Prop::bind(move || match props.variant.get() { CarrierSelectorVariant::List => RadioGroupVariant::List, CarrierSelectorVariant::Card => RadioGroupVariant::Card }))
                )
                .child(
                    rating().label(copy::CR_SCORE()).value(Prop::bind(move || props.scores.with(|s| s.get(pick.get() as usize).copied().unwrap_or_default()))).total(5).step(copy::CR_STEP()).format(copy::CR_FORMAT()).variant(RatingVariant::Bars).disabled(true)
                )
                .child(
                    button().label(copy::CR_BOOK()).variant(ButtonVariant::Primary).on_press(move || cx.emit(CarrierSelectorEvent::Book(pick.get())))
                )
        })
    })
}
