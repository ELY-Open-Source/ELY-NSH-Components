//! 1549 SmokeCoAlert: the smoke and carbon monoxide alarm: the CO reading on a gauge, and a danger alert to silence while smoke is found. (compose 7fde77d6)

use ely_nsh_base::{AlertVariant, AnalogGaugeVariant, Size, StackVariant, alert, analog_gauge, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SmokeCoAlert`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SmokeCoAlertProps {
    /// Where the alarm is.
    #[prop(default)]
    pub room: Prop<SharedString>,
    /// The carbon monoxide reading in ppm.
    #[prop(default)]
    pub ppm: Prop<f32>,
    /// Smoke is found.
    #[prop(default)]
    pub breached: Prop<bool>,
    /// A panel or ink gauge.
    #[prop(default)]
    pub variant: Prop<SmokeCoAlertVariant>,
}

/// The looks of [`SmokeCoAlert`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SmokeCoAlertVariant {
    /// A panel gauge.
    #[default]
    Panel,
    /// An ink gauge.
    Ink,
}

/// What a [`SmokeCoAlert`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SmokeCoAlertEvent {
    /// The alarm was silenced.
    Silence,
    /// The all clear was dismissed.
    Dismiss,
}

/// the smoke and carbon monoxide alarm: the CO reading on a gauge, and a danger alert to silence while smoke is found.
#[component]
pub fn SmokeCoAlert(props: SmokeCoAlertProps, cx: Scope<SmokeCoAlertEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    alert().title(Prop::bind(move || SharedString::from(if props.breached.get() { copy::SM_SMOKE() } else { copy::SM_CLEAR() }))).body(props.room)
                        .action(Prop::bind(move || SharedString::from(if props.breached.get() { copy::SM_SILENCE() } else { SharedString::default() }))).dismiss(copy::SM_DISMISS())
                        .variant(Prop::bind(move || if props.breached.get() { AlertVariant::Danger } else { AlertVariant::Success }))
                        .on_action(move || cx.emit(SmokeCoAlertEvent::Silence))
                        .on_dismiss(move || cx.emit(SmokeCoAlertEvent::Dismiss))
                )
                .child(
                    analog_gauge().label(copy::SM_CO()).value(props.ppm).min(0.0).max(100.0).labels(split(copy::SM_GAUGE())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { SmokeCoAlertVariant::Panel => AnalogGaugeVariant::Panel, SmokeCoAlertVariant::Ink => AnalogGaugeVariant::Ink }))
                )
        })
    })
}
