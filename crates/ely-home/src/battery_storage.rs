//! 1562 BatteryStorage: the home battery: its charge, the power in or out now, and the mode it runs in. (compose 7fde77d6)

use ely_nsh_base::{BatteryGaugeVariant, NumberDisplayVariant, RadioGroupVariant, Size, StackVariant, battery_gauge, number_display, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BatteryStorage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BatteryStorageProps {
    /// The charge, 0 to 1.
    #[prop(default)]
    pub charge: Prop<f32>,
    /// It is charging.
    #[prop(default)]
    pub charging: Prop<bool>,
    /// The power in or out now, in kW.
    #[prop(default)]
    pub power: Prop<f64>,
    /// The mode: 0 self-use, 1 backup, 2 time of use.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// Cells or bar gauge.
    #[prop(default)]
    pub variant: Prop<BatteryStorageVariant>,
}

/// The looks of [`BatteryStorage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BatteryStorageVariant {
    /// Cells.
    #[default]
    Cells,
    /// A bar.
    Bar,
}

/// What a [`BatteryStorage`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BatteryStorageEvent {
    /// Another mode was chosen.
    #[args(mode)]
    Mode(u32),
}

/// the home battery: its charge, the power in or out now, and the mode it runs in.
#[component]
pub fn BatteryStorage(props: BatteryStorageProps, cx: Scope<BatteryStorageEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            battery_gauge().label(copy::BS_LABEL()).value(props.charge).charging(props.charging).labels(split(copy::BS_WORDS())).size(Size::Large)
                                .variant(Prop::bind(move || match props.variant.get() { BatteryStorageVariant::Cells => BatteryGaugeVariant::Cells, BatteryStorageVariant::Bar => BatteryGaugeVariant::Bar }))
                        )
                        .child(
                            number_display().label(copy::BS_POWER()).value(props.power).decimals(1).unit(copy::BS_UNIT()).variant(NumberDisplayVariant::Delta)
                        )
                )
                .child(
                    radio_group().label(copy::BS_MODE()).items(split(copy::BS_MODES())).hints(split(copy::BS_HINTS())).value(props.mode).size(Size::Small).variant(RadioGroupVariant::List)
                        .on_change(move |i: &u32| cx.emit(BatteryStorageEvent::Mode(*i)))
                )
        })
    })
}
