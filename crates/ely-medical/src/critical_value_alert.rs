//! 0879 CriticalValueAlert: a critical lab value that must be acknowledged: the test and value large in a dialog that cannot be waved away, when it was reported, a hold to acknowledge, and a key to call the lab back. (compose 7c58d73b)

use ely_nsh_base::{ButtonVariant, DialogVariant, HoldButtonVariant, MonoReadoutVariant, Size, button, dialog, hold_button, mono_readout, number_display, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CriticalValueAlert`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CriticalValueAlertProps {
    /// The alert is up.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The test.
    #[prop(default)]
    pub test: Prop<SharedString>,
    /// The critical value.
    #[prop(default)]
    pub value: Prop<f64>,
    /// Its unit.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// When the lab reported it.
    #[prop(default)]
    pub reported: Prop<SharedString>,
    /// The hold key's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`CriticalValueAlert`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CriticalValueAlertEvent {
    /// It was acknowledged.
    Acknowledge,
    /// Calling the lab back was asked for.
    Call,
}

/// a critical lab value that must be acknowledged: the test and value large in a dialog that cannot be waved away, when it was reported, a hold to acknowledge, and a key to call the lab back.
#[component]
pub fn CriticalValueAlert(props: CriticalValueAlertProps, cx: Scope<CriticalValueAlertEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            dialog().open(props.open).title(copy::CV_TITLE()).variant(DialogVariant::Destructive)
                .child(
                    number_display().label(props.test).value(props.value).decimals(1).unit(props.unit).size(Size::Large)
                )
                .child(
                    mono_readout().label(copy::CV_REPORTED()).value(props.reported).variant(MonoReadoutVariant::Frame)
                )
                .child(
                    text().text(copy::CV_BODY())
                )
                .child(
                    hold_button().label(copy::CV_HOLD()).variant(HoldButtonVariant::Emergency).size(props.size).on_confirm(move || cx.emit(CriticalValueAlertEvent::Acknowledge))
                )
                .child(
                    button().label(copy::CV_CALL()).variant(ButtonVariant::Outline).on_press(move || cx.emit(CriticalValueAlertEvent::Call))
                )
        })
    })
}
