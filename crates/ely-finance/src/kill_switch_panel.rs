//! 0455 KillSwitchPanel: the emergency stop: held through to halt all trading and pull working orders, the halted state lit until trading resumes. (compose b5d59089)

use ely_nsh_base::{ButtonVariant, HoldButtonVariant, LedIndicatorVariant, PanelVariant, Size, StackVariant, TextVariant, button, hold_button, led_indicator, panel, stack, switch, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`KillSwitchPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct KillSwitchPanelProps {
    /// Trading is halted.
    #[prop(default)]
    pub halted: Prop<bool>,
    /// Working orders that would be pulled.
    #[prop(default)]
    pub working: Prop<u32>,
    /// The key's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`KillSwitchPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KillSwitchPanelEvent {
    /// Trading was halted; whether working orders are pulled.
    #[args(cancel)]
    Halt(bool),
    /// Trading was resumed.
    Resume,
}

/// the emergency stop: held through to halt all trading and pull working orders, the halted state lit until trading resumes.
#[component]
pub fn KillSwitchPanel(props: KillSwitchPanelProps, cx: Scope<KillSwitchPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let cancel = signal(true);
            panel().title(copy::KS_TITLE()).variant(PanelVariant::Ink)
                .child(
                    stack().variant(StackVariant::Row).size(props.size)
                        .child(
                            led_indicator().label(copy::KS_STATE()).lit(props.halted).on(copy::KS_HALTED()).off(copy::KS_ACTIVE()).variant(LedIndicatorVariant::Signal).size(props.size)
                        )
                        .child(
                            text().text(Prop::bind(move || SharedString::from(copy::KS_WORKING().replace("{n}", &props.working.get().to_string())))).variant(TextVariant::Muted)
                        )
                )
                .child(
                    switch().label(copy::KS_CANCEL()).on(copy::KS_YES()).off(copy::KS_NO()).checked(Prop::bind(move || cancel.get())).disabled(props.halted).size(props.size).on_change(move |on: &bool| cancel.set(*on))
                )
                .child(
                    hold_button().label(copy::KS_HALT()).variant(HoldButtonVariant::Emergency).disabled(props.halted).size(props.size).on_confirm(move || cx.emit(KillSwitchPanelEvent::Halt(cancel.get())))
                )
                .child(
                    button().label(copy::KS_RESUME()).variant(ButtonVariant::Outline).disabled(Prop::bind(move || !props.halted.get())).size(props.size).on_press(move || cx.emit(KillSwitchPanelEvent::Resume))
                )
        })
    })
}
