//! 2353 FireSuppression: fire suppression: a lamp for each detector, a rocker to arm the system, and a held key to discharge the agent. (compose df1b3680)

use ely_nsh_base::{HeadingVariant, HoldButtonVariant, LedIndicatorVariant, RockerSwitchVariant, StackVariant, heading, hold_button, led_indicator, rocker_switch, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FireSuppression`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FireSuppressionProps {
    /// Each detector.
    #[prop(default)]
    pub detectors: Prop<Vec<SharedString>>,
    /// The detectors tripped, by place.
    #[prop(default)]
    pub tripped: Prop<Vec<u32>>,
    /// Armed.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Accent or ink.
    #[prop(default)]
    pub variant: Prop<FireSuppressionVariant>,
}

/// The looks of [`FireSuppression`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FireSuppressionVariant {
    /// Accent.
    #[default]
    Accent,
    /// Ink.
    Ink,
}

/// What a [`FireSuppression`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FireSuppressionEvent {
    /// The system was armed or disarmed.
    #[args(armed)]
    Arm(bool),
    /// Discharge was held.
    Discharge,
}

/// fire suppression: a lamp for each detector, a rocker to arm the system, and a held key to discharge the agent.
#[component]
pub fn FireSuppression(props: FireSuppressionProps, cx: Scope<FireSuppressionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let lamps = dynamic(move || stack().variant(StackVariant::Grid).columns(2).children(props.detectors.get().into_iter().enumerate().map(move |(i, d)|
              led_indicator().label(d).lit(props.tripped.with(|t| t.contains(&(i as u32)))).on(copy::FS_TRIPPED()).off(copy::FS_CLEAR()).variant(LedIndicatorVariant::Accent).into_element()).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::FS_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    lamps
                )
                .child(
                    rocker_switch().label(copy::FS_ARM()).on(copy::FS_ARMED()).off(copy::FS_SAFE()).checked(props.checked)
                        .variant(Prop::bind(move || match props.variant.get() { FireSuppressionVariant::Accent => RockerSwitchVariant::Accent, FireSuppressionVariant::Ink => RockerSwitchVariant::Ink }))
                        .on_change(move |b: &bool| cx.emit(FireSuppressionEvent::Arm(*b)))
                )
                .child(
                    hold_button().label(copy::FS_DISCHARGE()).variant(HoldButtonVariant::Emergency).on_confirm(move || cx.emit(FireSuppressionEvent::Discharge))
                )
        })
    })
}
