//! 2186 TankLevel: a tank's level: its name with the volume held of the capacity, the fill as a column of segments, and the high and low alarms lit when crossed. (compose 0b56c0d9)

use ely_nsh_base::{LedBarVariant, LedIndicatorVariant, Size, StackVariant, label, led_bar, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TankLevel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TankLevelProps {
    /// The tank.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The volume held.
    #[prop(default)]
    pub level: Prop<f64>,
    /// The volume it holds.
    #[prop(default)]
    pub capacity: Prop<f64>,
    /// The high alarm, as a share 0 to 1.
    #[prop(default)]
    pub high: Prop<f64>,
    /// The low alarm, as a share 0 to 1.
    #[prop(default)]
    pub low: Prop<f64>,
    /// The volume unit.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// Blocks or dots.
    #[prop(default)]
    pub variant: Prop<TankLevelVariant>,
}

/// The looks of [`TankLevel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TankLevelVariant {
    /// Blocks.
    #[default]
    Block,
    /// Dots.
    Dot,
}

/// a tank's level: its name with the volume held of the capacity, the fill as a column of segments, and the high and low alarms lit when crossed.
#[component]
pub fn TankLevel(props: TankLevelProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let share = move || { let c = props.capacity.get(); if c <= 0.0 { 0.0 } else { (props.level.get() / c).clamp(0.0, 1.0) } };
            stack().variant(StackVariant::Column)
                .child(
                    label().text(props.name)
                        .note(Prop::bind(move || SharedString::from(copy::TL_HELD().replace("{n}", &format!("{:.1}", props.level.get())).replace("{max}", &format!("{:.0}", props.capacity.get())).replace("{unit}", &props.unit.get()))))
                )
                .child(
                    led_bar().label(props.name).value(Prop::bind(move || share() as f32)).readout(copy::TL_READOUT()).segments(20u32).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { TankLevelVariant::Block => LedBarVariant::Block, TankLevelVariant::Dot => LedBarVariant::Dot }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(copy::TL_HIGH()).lit(Prop::bind(move || share() >= props.high.get())).on(copy::TL_ALARM()).off(copy::TL_CLEAR()).variant(LedIndicatorVariant::Accent)
                        )
                        .child(
                            led_indicator().label(copy::TL_LOW()).lit(Prop::bind(move || share() <= props.low.get())).on(copy::TL_ALARM()).off(copy::TL_CLEAR()).variant(LedIndicatorVariant::Accent)
                        )
                )
        })
    })
}
