//! 1454 LevelIndicator: the camera's level: the roll on a gauge, the pitch as a readout, and a key to set level here. (compose dd463052)

use ely_nsh_base::{AnalogGaugeVariant, ButtonVariant, MonoReadoutVariant, Size, StackVariant, analog_gauge, button, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LevelIndicator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LevelIndicatorProps {
    /// The roll in degrees, -45 to 45.
    #[prop(default)]
    pub roll: Prop<f32>,
    /// The pitch in degrees.
    #[prop(default)]
    pub pitch: Prop<f32>,
    /// Panel or ink gauge.
    #[prop(default)]
    pub variant: Prop<LevelIndicatorVariant>,
}

/// The looks of [`LevelIndicator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LevelIndicatorVariant {
    /// A panel gauge.
    #[default]
    Panel,
    /// An ink gauge.
    Ink,
}

/// What a [`LevelIndicator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LevelIndicatorEvent {
    /// Set level was pressed.
    Calibrate,
}

/// the camera's level: the roll on a gauge, the pitch as a readout, and a key to set level here.
#[component]
pub fn LevelIndicator(props: LevelIndicatorProps, cx: Scope<LevelIndicatorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    analog_gauge().label(copy::LI_ROLL()).value(props.roll).min(-45.0).max(45.0).labels(split(copy::LI_SCALE())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { LevelIndicatorVariant::Panel => AnalogGaugeVariant::Panel, LevelIndicatorVariant::Ink => AnalogGaugeVariant::Ink }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::LI_PITCH()).value(Prop::bind(move || SharedString::from(format!("{:+.1}", props.pitch.get())))).unit(copy::LI_DEGREES()).places(5).variant(MonoReadoutVariant::Frame).size(Size::Small)
                        )
                        .child(
                            button().label(copy::LI_CALIBRATE()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(LevelIndicatorEvent::Calibrate))
                        )
                )
        })
    })
}
