//! 2190 MotorStatus: a motor's health at a glance: its state, the current drawn against the rating on a dial, and its temperature, speed and vibration. (compose 0b56c0d9)

use ely_nsh_base::{AnalogGaugeVariant, HeadingVariant, Size, StackVariant, StatusDotVariant, analog_gauge, heading, kpi_strip, stack, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MotorStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MotorStatusProps {
    /// The motor.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Current drawn.
    #[prop(default)]
    pub amps: Prop<f32>,
    /// Rated current.
    #[prop(default)]
    pub rated: Prop<f32>,
    /// Temperature, speed and vibration, with units.
    #[prop(default)]
    pub readings: Prop<Vec<SharedString>>,
    /// 0 running, 1 idle, 2 fault, 3 off.
    #[prop(default)]
    pub state: Prop<u32>,
    /// Panel or ink dial.
    #[prop(default)]
    pub variant: Prop<MotorStatusVariant>,
}

/// The looks of [`MotorStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MotorStatusVariant {
    /// A panel dial.
    #[default]
    Panel,
    /// An ink dial.
    Ink,
}

/// a motor's health at a glance: its state, the current drawn against the rating on a dial, and its temperature, speed and vibration.
#[component]
pub fn MotorStatus(props: MotorStatusProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.name).variant(HeadingVariant::Section)
                        )
                        .child(
                            dynamic(move || { let s = props.state.get(); status_dot().label(split(copy::MS_STATES()).get(s as usize).cloned().unwrap_or_default())
                                .variant(match s { 0 => StatusDotVariant::Online, 1 => StatusDotVariant::Idle, 2 => StatusDotVariant::Busy, _ => StatusDotVariant::Offline }) })
                        )
                )
                .child(
                    analog_gauge().label(copy::MS_CURRENT()).value(props.amps).min(0.0).max(Prop::bind(move || props.rated.get().max(1.0) * 1.25)).labels(split(copy::MS_GAUGE())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { MotorStatusVariant::Panel => AnalogGaugeVariant::Panel, MotorStatusVariant::Ink => AnalogGaugeVariant::Ink }))
                )
                .child(
                    kpi_strip().label(copy::MS_READINGS()).items(split(copy::MS_TERMS())).values(props.readings)
                )
        })
    })
}
