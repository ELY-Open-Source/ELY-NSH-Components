//! 2200 EmergencyStopButton: the emergency stop: a key held to trip, a lamp while tripped, and a reset once it is safe. (compose 247baaca)

use ely_nsh_base::{ButtonVariant, HeadingVariant, HoldButtonVariant, LedIndicatorVariant, Size, StackVariant, button, heading, hold_button, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EmergencyStopButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EmergencyStopButtonProps {
    /// What it stops.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Whether it is tripped.
    #[prop(default)]
    pub halted: Prop<bool>,
    /// Accent or signal lamp.
    #[prop(default)]
    pub variant: Prop<EmergencyStopButtonVariant>,
}

/// The looks of [`EmergencyStopButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EmergencyStopButtonVariant {
    /// An accent lamp.
    #[default]
    Accent,
    /// A signal lamp.
    Signal,
}

/// What a [`EmergencyStopButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EmergencyStopButtonEvent {
    /// The stop was tripped.
    Stop,
    /// A reset was asked for.
    Reset,
}

/// the emergency stop: a key held to trip, a lamp while tripped, and a reset once it is safe.
#[component]
pub fn EmergencyStopButton(props: EmergencyStopButtonProps, cx: Scope<EmergencyStopButtonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.name).variant(HeadingVariant::Section)
                )
                .child(
                    hold_button().label(copy::ES_HOLD()).variant(HoldButtonVariant::Emergency).size(Size::Large).disabled(props.halted).on_confirm(move || cx.emit(EmergencyStopButtonEvent::Stop))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(copy::ES_STATE()).lit(props.halted).on(copy::ES_TRIPPED()).off(copy::ES_ARMED())
                                .variant(Prop::bind(move || match props.variant.get() { EmergencyStopButtonVariant::Accent => LedIndicatorVariant::Accent, EmergencyStopButtonVariant::Signal => LedIndicatorVariant::Signal }))
                        )
                        .child(
                            button().label(copy::ES_RESET()).variant(ButtonVariant::Outline).disabled(Prop::bind(move || !props.halted.get())).on_press(move || cx.emit(EmergencyStopButtonEvent::Reset))
                        )
                )
        })
    })
}
