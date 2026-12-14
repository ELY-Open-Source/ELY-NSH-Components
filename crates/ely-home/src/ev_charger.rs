//! 1563 EvCharger: the car charger: a lamp while the car is plugged in, the car's charge, the rate now, the current limit, and a key to start or stop. (compose 7fde77d6)

use ely_nsh_base::{ButtonVariant, LedIndicatorVariant, NumberRange, ProgressBarVariant, Size, SliderVariant, StackVariant, button, led_indicator, number_display, progress_bar, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EvCharger`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EvChargerProps {
    /// The car is plugged in.
    #[prop(default)]
    pub connected: Prop<bool>,
    /// It is charging.
    #[prop(default)]
    pub running: Prop<bool>,
    /// The car's charge, 0 to 100.
    #[prop(default)]
    pub charge: Prop<f64>,
    /// The rate now, in kW.
    #[prop(default)]
    pub kw: Prop<f64>,
    /// The current limit, 6 to 32 A.
    #[prop(default)]
    pub amps: Prop<f64>,
    /// Fill or cell bar.
    #[prop(default)]
    pub variant: Prop<EvChargerVariant>,
}

/// The looks of [`EvCharger`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EvChargerVariant {
    /// A fill bar.
    #[default]
    Fill,
    /// A cell bar.
    Cells,
}

/// What a [`EvCharger`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EvChargerEvent {
    /// Charging was started or stopped.
    #[args(on)]
    Run(bool),
    /// The current limit moved.
    #[args(amps)]
    Amps(f64),
}

/// the car charger: a lamp while the car is plugged in, the car's charge, the rate now, the current limit, and a key to start or stop.
#[component]
pub fn EvCharger(props: EvChargerProps, cx: Scope<EvChargerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    led_indicator().label(copy::EV_PLUG()).lit(props.connected).on(copy::EV_PLUGGED()).off(copy::EV_UNPLUGGED()).variant(LedIndicatorVariant::Accent)
                )
                .child(
                    progress_bar().label(copy::EV_CHARGE()).value(props.charge).format(copy::EV_PERCENT())
                        .variant(Prop::bind(move || match props.variant.get() { EvChargerVariant::Fill => ProgressBarVariant::Fill, EvChargerVariant::Cells => ProgressBarVariant::Cells }))
                )
                .child(
                    number_display().label(copy::EV_RATE()).value(props.kw).decimals(1).unit(copy::EV_UNIT()).size(Size::Small)
                )
                .child(
                    slider().label(copy::EV_LIMIT()).format(copy::EV_AMPS()).value(Prop::bind(move || vec![props.amps.get()])).range(NumberRange::new(6.0, 32.0, 1.0)).variant(SliderVariant::Steps).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| cx.emit(EvChargerEvent::Amps(v.first().copied().unwrap_or(6.0))))
                )
                .child(
                    button().label(Prop::bind(move || SharedString::from(if props.running.get() { copy::EV_STOP() } else { copy::EV_START() }))).variant(ButtonVariant::Primary).size(Size::Small)
                        .on_press(move || cx.emit(EvChargerEvent::Run(!props.running.get())))
                )
        })
    })
}
