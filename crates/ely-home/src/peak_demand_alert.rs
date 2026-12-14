//! 1575 PeakDemandAlert: the home is near its peak power limit: a warning with the draw now, a key to shed loads, and how close it is as a row of lamps. (compose 7fde77d6)

use ely_nsh_base::{AlertVariant, LedBarVariant, StackVariant, alert, led_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PeakDemandAlert`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PeakDemandAlertProps {
    /// The draw now against the limit, as shown.
    #[prop(default)]
    pub draw: Prop<SharedString>,
    /// The draw as a share of the limit, 0 to 1.
    #[prop(default)]
    pub share: Prop<f32>,
    /// A warning or danger alert.
    #[prop(default)]
    pub variant: Prop<PeakDemandAlertVariant>,
}

/// The looks of [`PeakDemandAlert`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PeakDemandAlertVariant {
    /// A warning.
    #[default]
    Warning,
    /// Danger.
    Danger,
}

/// What a [`PeakDemandAlert`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PeakDemandAlertEvent {
    /// Shed loads was pressed.
    Shed,
    /// The warning was dismissed.
    Dismiss,
}

/// the home is near its peak power limit: a warning with the draw now, a key to shed loads, and how close it is as a row of lamps.
#[component]
pub fn PeakDemandAlert(props: PeakDemandAlertProps, cx: Scope<PeakDemandAlertEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    alert().title(copy::PK_TITLE()).body(props.draw).action(copy::PK_SHED()).dismiss(copy::PK_DISMISS())
                        .variant(Prop::bind(move || match props.variant.get() { PeakDemandAlertVariant::Warning => AlertVariant::Warning, PeakDemandAlertVariant::Danger => AlertVariant::Danger }))
                        .on_action(move || cx.emit(PeakDemandAlertEvent::Shed))
                        .on_dismiss(move || cx.emit(PeakDemandAlertEvent::Dismiss))
                )
                .child(
                    led_bar().label(copy::PK_LOAD()).value(props.share).readout(copy::PK_PERCENT()).segments(12).variant(LedBarVariant::Block)
                )
        })
    })
}
