//! 1712 RemoteClimate: cooling or warming the car before getting in: a power key, the temperature to step, and extras to add. (compose eaaaed5c)

use ely_nsh_base::{ChipSelectVariant, NumberFieldVariant, NumberRange, StackVariant, chip_select, number_field, power_toggle, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RemoteClimate`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RemoteClimateProps {
    /// Climate is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The target in °C.
    #[prop(default)]
    pub celsius: Prop<f64>,
    /// The extras on.
    #[prop(default)]
    pub extras: Prop<Vec<SharedString>>,
    /// Outline or accent chips.
    #[prop(default)]
    pub variant: Prop<RemoteClimateVariant>,
}

/// The looks of [`RemoteClimate`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RemoteClimateVariant {
    /// Outline chips.
    #[default]
    Outline,
    /// Accent chips.
    Accent,
}

/// What a [`RemoteClimate`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RemoteClimateEvent {
    /// Climate was switched.
    #[args(on)]
    Change(bool),
    /// The target was stepped.
    #[args(celsius)]
    Temp(f64),
    /// The extras changed.
    #[args(extras)]
    Extras(Vec<String>),
}

/// cooling or warming the car before getting in: a power key, the temperature to step, and extras to add.
#[component]
pub fn RemoteClimate(props: RemoteClimateProps, cx: Scope<RemoteClimateEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            power_toggle().label(copy::RC_LABEL()).on(copy::RC_ON()).off(copy::RC_OFF()).checked(props.checked).on_change(move |v: &bool| cx.emit(RemoteClimateEvent::Change(*v)))
                        )
                        .child(
                            number_field().label(copy::RC_TARGET()).value(props.celsius).range(NumberRange::new(16.0, 28.0, 0.5)).units(split(copy::RC_UNIT())).variant(NumberFieldVariant::Spin)
                                .on_change(move |v: &f64| cx.emit(RemoteClimateEvent::Temp(*v)))
                        )
                )
                .child(
                    chip_select().label(copy::RC_EXTRAS()).items(split(copy::RC_ITEMS())).value(props.extras)
                        .variant(Prop::bind(move || match props.variant.get() { RemoteClimateVariant::Outline => ChipSelectVariant::Outline, RemoteClimateVariant::Accent => ChipSelectVariant::Accent }))
                        .on_change(move |v: &Vec<String>| cx.emit(RemoteClimateEvent::Extras(v.clone())))
                )
        })
    })
}
