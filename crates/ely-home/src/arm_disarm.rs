//! 1546 ArmDisarm: arm or disarm in one row, with the exit delay counting down to the moment the alarm goes live. (compose 7fde77d6)

use ely_nsh_base::{CountdownVariant, SegmentedControlVariant, Size, StackVariant, countdown, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ArmDisarm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ArmDisarmProps {
    /// The mode: 0 disarm, 1 home, 2 away.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// When the exit delay ends, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub until: Prop<f64>,
    /// Outline or solid keys.
    #[prop(default)]
    pub variant: Prop<ArmDisarmVariant>,
}

/// The looks of [`ArmDisarm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ArmDisarmVariant {
    /// Outline keys.
    #[default]
    Outline,
    /// Solid keys.
    Solid,
}

/// What a [`ArmDisarm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ArmDisarmEvent {
    /// Another mode was chosen.
    #[args(mode)]
    Change(u32),
}

/// arm or disarm in one row, with the exit delay counting down to the moment the alarm goes live.
#[component]
pub fn ArmDisarm(props: ArmDisarmProps, cx: Scope<ArmDisarmEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::AD_LABEL()).items(split(copy::AD_MODES())).value(props.mode)
                        .variant(Prop::bind(move || match props.variant.get() { ArmDisarmVariant::Outline => SegmentedControlVariant::Outline, ArmDisarmVariant::Solid => SegmentedControlVariant::Solid }))
                        .on_change(move |i: &u32| cx.emit(ArmDisarmEvent::Change(*i)))
                )
                .child(
                    countdown().label(copy::AD_DELAY()).target(props.until).units(split(copy::AD_UNITS())).done(copy::AD_DONE()).variant(CountdownVariant::Inline).size(Size::Small)
                )
        })
    })
}
