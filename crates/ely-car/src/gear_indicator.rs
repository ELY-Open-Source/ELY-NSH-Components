//! 1617 GearIndicator: the gear selector's position as a column of lit legends, and the gear held in drive. (compose eaaaed5c)

use ely_nsh_base::{ModeSelectorVariant, Size, StackVariant, mode_selector, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GearIndicator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GearIndicatorProps {
    /// The position: 0 park, 1 reverse, 2 neutral, 3 drive.
    #[prop(default)]
    pub gear: Prop<u32>,
    /// The gear held in drive, 1 up.
    #[prop(default)]
    pub step: Prop<u32>,
    /// Bone or ink legends.
    #[prop(default)]
    pub variant: Prop<GearIndicatorVariant>,
}

/// The looks of [`GearIndicator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GearIndicatorVariant {
    /// Bone legends.
    #[default]
    Bone,
    /// Ink legends.
    Ink,
}

/// What a [`GearIndicator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GearIndicatorEvent {
    /// The position was stepped.
    #[args(gear)]
    Change(u32),
}

/// the gear selector's position as a column of lit legends, and the gear held in drive.
#[component]
pub fn GearIndicator(props: GearIndicatorProps, cx: Scope<GearIndicatorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    mode_selector().label(copy::GI_LABEL()).modes(split(copy::GI_GEARS())).value(props.gear).labels(split(copy::GI_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { GearIndicatorVariant::Bone => ModeSelectorVariant::Bone, GearIndicatorVariant::Ink => ModeSelectorVariant::Ink }))
                        .on_change(move |i: &u32| cx.emit(GearIndicatorEvent::Change(*i)))
                )
                .child(
                    number_display().label(copy::GI_STEP()).value(Prop::bind(move || props.step.get() as f64)).size(Size::Large)
                )
        })
    })
}
