//! 1804 PriceAlertTravel: watching a fare: the route's price now with its trend, a slider for the price to wait for, and a switch to be told when it drops. (compose f117ead0)

use ely_nsh_base::{NumberRange, SliderVariant, StackVariant, StatCardVariant, SwitchVariant, slider, stack, stat_card, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PriceAlertTravel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PriceAlertTravelProps {
    /// The route watched.
    #[prop(default)]
    pub route: Prop<SharedString>,
    /// The price now, as shown.
    #[prop(default)]
    pub price: Prop<SharedString>,
    /// The price over the last weeks, oldest first.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// The price to wait for.
    #[prop(default)]
    pub target: Prop<f64>,
    /// Alerts are on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// A plate or ink card.
    #[prop(default)]
    pub variant: Prop<PriceAlertTravelVariant>,
}

/// The looks of [`PriceAlertTravel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PriceAlertTravelVariant {
    /// A plate.
    #[default]
    Plate,
    /// Ink.
    Ink,
}

/// What a [`PriceAlertTravel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PriceAlertTravelEvent {
    /// The target moved.
    #[args(price)]
    Target(f64),
    /// Alerts were switched.
    #[args(on)]
    Alert(bool),
}

/// watching a fare: the route's price now with its trend, a slider for the price to wait for, and a switch to be told when it drops.
#[component]
pub fn PriceAlertTravel(props: PriceAlertTravelProps, cx: Scope<PriceAlertTravelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(props.route).value(props.price).period(copy::PL_PERIOD()).trend(props.trend)
                        .variant(Prop::bind(move || match props.variant.get() { PriceAlertTravelVariant::Plate => StatCardVariant::Plate, PriceAlertTravelVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    slider().label(copy::PL_TARGET()).format(copy::PL_TARGET_READ()).value(Prop::bind(move || vec![props.target.get()])).range(NumberRange::new(20.0, 1000.0, 10.0)).variant(SliderVariant::Bar)
                        .on_change(move |v: &Vec<f64>| cx.emit(PriceAlertTravelEvent::Target(v.first().copied().unwrap_or(0.0))))
                )
                .child(
                    switch().label(copy::PL_ALERT()).hint(copy::PL_ALERT_HINT()).on(copy::PL_ON()).off(copy::PL_OFF()).checked(props.checked).variant(SwitchVariant::Fill)
                        .on_change(move |v: &bool| cx.emit(PriceAlertTravelEvent::Alert(*v)))
                )
        })
    })
}
