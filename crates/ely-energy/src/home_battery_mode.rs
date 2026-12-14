//! 2381 HomeBatteryMode: the home battery: its charge, the mode it runs in, and the charge it keeps back for outages. (compose df1b3680)

use ely_nsh_base::{BatteryGaugeVariant, NumberRange, RadioGroupVariant, SliderVariant, StackVariant, battery_gauge, radio_group, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HomeBatteryMode`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HomeBatteryModeProps {
    /// The charge, 0 to 1.
    #[prop(default)]
    pub charge: Prop<f32>,
    /// Charging.
    #[prop(default)]
    pub charging: Prop<bool>,
    /// The mode.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// The charge kept back, in percent.
    #[prop(default)]
    pub reserve: Prop<f64>,
    /// Cards or a list.
    #[prop(default)]
    pub variant: Prop<HomeBatteryModeVariant>,
}

/// The looks of [`HomeBatteryMode`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HomeBatteryModeVariant {
    /// Cards.
    #[default]
    Card,
    /// A list.
    List,
}

/// What a [`HomeBatteryMode`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HomeBatteryModeEvent {
    /// The mode changed.
    #[args(mode)]
    Mode(u32),
    /// The reserve changed.
    #[args(reserve)]
    Reserve(f64),
}

/// the home battery: its charge, the mode it runs in, and the charge it keeps back for outages.
#[component]
pub fn HomeBatteryMode(props: HomeBatteryModeProps, cx: Scope<HomeBatteryModeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    battery_gauge().label(copy::HM_CHARGE()).value(props.charge).charging(props.charging).labels(split(copy::HM_GAUGE())).variant(BatteryGaugeVariant::Bar)
                )
                .child(
                    radio_group().label(copy::HM_MODE()).items(split(copy::HM_MODES())).hints(split(copy::HM_HINTS())).value(props.mode)
                        .variant(Prop::bind(move || match props.variant.get() { HomeBatteryModeVariant::Card => RadioGroupVariant::Card, HomeBatteryModeVariant::List => RadioGroupVariant::List }))
                        .on_change(move |i: &u32| cx.emit(HomeBatteryModeEvent::Mode(*i)))
                )
                .child(
                    slider().label(copy::HM_RESERVE()).value(Prop::bind(move || vec![props.reserve.get()])).range(NumberRange::new(0.0, 100.0, 5.0)).format(copy::HM_PERCENT()).variant(SliderVariant::Steps)
                        .on_change(move |v: &Vec<f64>| if let Some(&x) = v.first() { cx.emit(HomeBatteryModeEvent::Reserve(x)) })
                )
        })
    })
}
