//! 1545 AlarmPanel: the alarm keypad: a lamp for armed, the mode, and the PIN cells; a full PIN asks to apply the mode. (compose 7fde77d6)

use ely_nsh_base::{LedIndicatorVariant, ModeSelectorVariant, OtpInputVariant, StackVariant, led_indicator, mode_selector, otp_input, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AlarmPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AlarmPanelProps {
    /// The mode: 0 disarmed, 1 home, 2 away, 3 night.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// The last PIN was wrong.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Bone or ink mode keys.
    #[prop(default)]
    pub variant: Prop<AlarmPanelVariant>,
}

/// The looks of [`AlarmPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AlarmPanelVariant {
    /// Bone keys.
    #[default]
    Bone,
    /// Ink keys.
    Ink,
}

/// What a [`AlarmPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlarmPanelEvent {
    /// Another mode was chosen.
    #[args(mode)]
    Mode(u32),
    /// A full PIN was entered.
    #[args(pin)]
    Code(String),
}

/// the alarm keypad: a lamp for armed, the mode, and the PIN cells; a full PIN asks to apply the mode.
#[component]
pub fn AlarmPanel(props: AlarmPanelProps, cx: Scope<AlarmPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    led_indicator().label(copy::AP_STATE()).lit(Prop::bind(move || props.mode.get() > 0)).on(copy::AP_ARMED()).off(copy::AP_DISARMED()).variant(LedIndicatorVariant::Signal)
                )
                .child(
                    mode_selector().label(copy::AP_MODE()).modes(split(copy::AP_MODES())).value(props.mode).labels(split(copy::AP_MODE_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { AlarmPanelVariant::Bone => ModeSelectorVariant::Bone, AlarmPanelVariant::Ink => ModeSelectorVariant::Ink }))
                        .on_change(move |i: &u32| cx.emit(AlarmPanelEvent::Mode(*i)))
                )
                .child(
                    otp_input().label(copy::AP_PIN()).length(4).invalid(props.invalid).variant(OtpInputVariant::Pin).on_complete(move |c: &String| cx.emit(AlarmPanelEvent::Code(c.clone())))
                )
        })
    })
}
