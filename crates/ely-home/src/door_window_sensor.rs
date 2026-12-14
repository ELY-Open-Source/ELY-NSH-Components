//! 1548 DoorWindowSensor: one door or window contact: a lamp for open or shut, how long since it changed, and its battery. (compose 7fde77d6)

use ely_nsh_base::{BatteryGaugeVariant, LedIndicatorVariant, RelativeTimeVariant, Size, StackVariant, battery_gauge, led_indicator, relative_time, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DoorWindowSensor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DoorWindowSensorProps {
    /// The door or window.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// It stands open.
    #[prop(default)]
    pub open: Prop<bool>,
    /// When it last opened or shut, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub changed: Prop<f64>,
    /// The battery, 0 to 1.
    #[prop(default)]
    pub battery: Prop<f32>,
    /// Cells or bar battery.
    #[prop(default)]
    pub variant: Prop<DoorWindowSensorVariant>,
}

/// The looks of [`DoorWindowSensor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DoorWindowSensorVariant {
    /// A cell battery.
    #[default]
    Cells,
    /// A bar battery.
    Bar,
}

/// one door or window contact: a lamp for open or shut, how long since it changed, and its battery.
#[component]
pub fn DoorWindowSensor(props: DoorWindowSensorProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    led_indicator().label(props.name).lit(props.open).on(copy::DW_OPEN()).off(copy::DW_SHUT()).variant(LedIndicatorVariant::Accent)
                )
                .child(
                    relative_time().time(props.changed).label(copy::DW_SINCE()).units(split(copy::DW_UNITS())).variant(RelativeTimeVariant::Inline)
                )
                .child(
                    battery_gauge().label(copy::DW_BATTERY()).value(props.battery).labels(split(copy::DW_BATTERY_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { DoorWindowSensorVariant::Cells => BatteryGaugeVariant::Cells, DoorWindowSensorVariant::Bar => BatteryGaugeVariant::Bar }))
                )
        })
    })
}
