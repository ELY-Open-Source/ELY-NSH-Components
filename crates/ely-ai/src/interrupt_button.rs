//! 2555 InterruptButton: stopping a running agent: a lamp lit while it runs with the seconds so far, a key held down to stop it, and the shortcut that does the same. (compose 56501100)

use ely_nsh_base::{HoldButtonVariant, KbdVariant, LedIndicatorVariant, MonoReadoutVariant, Size, StackVariant, hold_button, kbd, led_indicator, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InterruptButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InterruptButtonProps {
    /// The agent is running.
    #[prop(default)]
    pub running: Prop<bool>,
    /// Seconds it has run.
    #[prop(default)]
    pub elapsed: Prop<f64>,
    /// Confirm, erase or emergency.
    #[prop(default)]
    pub variant: Prop<InterruptButtonVariant>,
}

/// The looks of [`InterruptButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InterruptButtonVariant {
    /// Emergency.
    #[default]
    Emergency,
    /// Confirm.
    Confirm,
    /// Erase.
    Erase,
}

/// What a [`InterruptButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InterruptButtonEvent {
    /// The agent was stopped.
    Interrupt,
}

/// stopping a running agent: a lamp lit while it runs with the seconds so far, a key held down to stop it, and the shortcut that does the same.
#[component]
pub fn InterruptButton(props: InterruptButtonProps, cx: Scope<InterruptButtonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    led_indicator().label(copy::IB_STATE()).lit(props.running).on(copy::IB_RUNNING()).off(copy::IB_IDLE()).variant(LedIndicatorVariant::Signal)
                )
                .child(
                    mono_readout().label(copy::IB_ELAPSED()).unit(copy::IB_SECONDS()).places(5u32).variant(MonoReadoutVariant::Lcd).size(Size::Small)
                        .value(Prop::bind(move || SharedString::from(format!("{:.1}", props.elapsed.get()))))
                )
                .child(
                    hold_button().label(copy::IB_HOLD()).disabled(Prop::bind(move || !props.running.get())).on_confirm(move || cx.emit(InterruptButtonEvent::Interrupt))
                        .variant(Prop::bind(move || match props.variant.get() { InterruptButtonVariant::Emergency => HoldButtonVariant::Emergency, InterruptButtonVariant::Confirm => HoldButtonVariant::Confirm, InterruptButtonVariant::Erase => HoldButtonVariant::Erase }))
                )
                .child(
                    kbd().keys(split(copy::IB_KEYS())).action(copy::IB_HOLD()).variant(KbdVariant::Outline).size(Size::Small)
                )
        })
    })
}
