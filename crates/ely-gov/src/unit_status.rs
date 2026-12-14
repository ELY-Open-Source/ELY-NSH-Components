//! 2492 UnitStatus: setting a unit's status: units with their status, the status keys for the chosen unit, and how many units are in each status. (compose 13cd6e1b)

use ely_nsh_base::{SegmentedControlVariant, Size, StackVariant, StatusBarVariant, list, segmented_control, stack, status_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`UnitStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct UnitStatusProps {
    /// The units.
    #[prop(default)]
    pub units: Prop<Vec<SharedString>>,
    /// Each unit: 0 available, 1 en route, 2 on scene, 3 off duty.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Outline or solid keys.
    #[prop(default)]
    pub variant: Prop<UnitStatusVariant>,
}

/// The looks of [`UnitStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum UnitStatusVariant {
    /// Outline keys.
    #[default]
    Outline,
    /// Solid keys.
    Solid,
}

/// What a [`UnitStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UnitStatusEvent {
    /// A unit's status was set.
    #[args(unit, status)]
    Set(u32, u32),
}

/// setting a unit's status: units with their status, the status keys for the chosen unit, and how many units are in each status.
#[component]
pub fn UnitStatus(props: UnitStatusProps, cx: Scope<UnitStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let nth = |s: SharedString, i: u32| ely_nsh_base::copy::part(s, i as usize);
            let at = signal(0u32);
            let state = move |i: u32| props.states.with(|s| s.get(i as usize).copied().unwrap_or(3));
            stack().variant(StackVariant::Column)
                .child(
                    list().label(copy::US_UNITS()).items(props.units).descriptions(Prop::bind(move || props.states.with(|s| s.iter().map(|x| nth(copy::US_STATES(), *x)).collect::<Vec<_>>()))).empty(copy::US_NONE()).size(Size::Small)
                        .on_select(move |i: &u32| at.set(*i))
                )
                .child(
                    segmented_control().label(Prop::bind(move || props.units.with(|u| u.get(at.get() as usize).cloned().unwrap_or_default()))).items(split(copy::US_STATES())).value(Prop::bind(move || state(at.get())))
                        .variant(Prop::bind(move || match props.variant.get() { UnitStatusVariant::Outline => SegmentedControlVariant::Outline, UnitStatusVariant::Solid => SegmentedControlVariant::Solid }))
                        .on_change(move |i: &u32| cx.emit(UnitStatusEvent::Set(at.get(), *i)))
                )
                .child(
                    status_bar().label(copy::US_TOTALS()).items(split(copy::US_STATES())).values(Prop::bind(move || (0..4u32).map(|k| SharedString::from(props.states.with(|s| s.iter().filter(|x| **x == k).count()).to_string())).collect::<Vec<_>>())).variant(StatusBarVariant::Bar)
                )
        })
    })
}
