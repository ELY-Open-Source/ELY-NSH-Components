//! 1584 DeviceStateTrigger: run when a device changes: the device found by name, the state it turns to, and how long it must stay so. (compose 7fde77d6)

use ely_nsh_base::{NumberFieldVariant, NumberRange, RadioGroupVariant, SelectItem, Size, StackVariant, combobox, number_field, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeviceStateTrigger`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeviceStateTriggerProps {
    /// The devices.
    #[prop(default)]
    pub devices: Prop<Vec<SharedString>>,
    /// The state: 0 turns on, 1 turns off, 2 opens, 3 closes.
    #[prop(default)]
    pub state: Prop<u32>,
    /// How long it must stay so, in minutes.
    #[prop(default)]
    pub minutes: Prop<f64>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<DeviceStateTriggerVariant>,
}

/// The looks of [`DeviceStateTrigger`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeviceStateTriggerVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`DeviceStateTrigger`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DeviceStateTriggerEvent {
    /// Another device was chosen.
    #[args(index)]
    Device(String),
    /// The state changed.
    #[args(state)]
    State(u32),
    /// The time changed.
    #[args(minutes)]
    Minutes(f64),
}

/// run when a device changes: the device found by name, the state it turns to, and how long it must stay so.
#[component]
pub fn DeviceStateTrigger(props: DeviceStateTriggerProps, cx: Scope<DeviceStateTriggerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let items = move || props.devices.with(|d| d.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    combobox().label(copy::DV_DEVICE()).items(Prop::bind(items)).placeholder(copy::DV_PLACEHOLDER()).empty(copy::DV_EMPTY()).size(Size::Small)
                        .on_change(move |v: &String| cx.emit(DeviceStateTriggerEvent::Device(v.clone())))
                )
                .child(
                    radio_group().label(copy::DV_STATE()).items(split(copy::DV_STATES())).value(props.state).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { DeviceStateTriggerVariant::List => RadioGroupVariant::List, DeviceStateTriggerVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| cx.emit(DeviceStateTriggerEvent::State(*i)))
                )
                .child(
                    number_field().label(copy::DV_FOR()).hint(copy::DV_HINT()).value(props.minutes).range(NumberRange::new(0.0, 240.0, 1.0)).units(split(copy::DV_UNITS())).variant(NumberFieldVariant::Unit).size(Size::Small)
                        .on_change(move |v: &f64| cx.emit(DeviceStateTriggerEvent::Minutes(*v)))
                )
        })
    })
}
