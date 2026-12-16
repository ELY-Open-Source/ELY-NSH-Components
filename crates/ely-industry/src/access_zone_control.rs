//! 2278 AccessZoneControl: access to restricted zones: each zone with who is inside, the chosen zone's door lock to switch, and whether it is locked now. (compose 247baaca)

use ely_nsh_base::{ListVariant, StackVariant, SwitchVariant, list, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AccessZoneControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AccessZoneControlProps {
    /// Each zone.
    #[prop(default)]
    pub zones: Prop<Vec<SharedString>>,
    /// Who is inside each.
    #[prop(default)]
    pub occupancy: Prop<Vec<SharedString>>,
    /// The zones locked now.
    #[prop(default)]
    pub locked: Prop<Vec<u32>>,
    /// Fill or dot switch.
    #[prop(default)]
    pub variant: Prop<AccessZoneControlVariant>,
}

/// The looks of [`AccessZoneControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AccessZoneControlVariant {
    /// A fill switch.
    #[default]
    Fill,
    /// A dot switch.
    Dot,
}

/// What a [`AccessZoneControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AccessZoneControlEvent {
    /// A zone was locked or opened.
    #[args(zone, locked)]
    Lock(u32, bool),
}

/// access to restricted zones: each zone with who is inside, the chosen zone's door lock to switch, and whether it is locked now.
#[component]
pub fn AccessZoneControl(props: AccessZoneControlProps, cx: Scope<AccessZoneControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    list().label(copy::AZ_ZONES()).items(props.zones).descriptions(props.occupancy).empty(copy::AZ_EMPTY()).variant(ListVariant::Rows).on_select(move |i: &u32| at.set(*i))
                )
                .child(
                    switch().label(Prop::bind(move || SharedString::from(copy::AZ_LOCK().replace("{zone}", &props.zones.with(|z| z.get(at.get() as usize).cloned().unwrap_or_default())))))
                        .hint(copy::AZ_HINT()).on(copy::AZ_LOCKED()).off(copy::AZ_OPEN()).checked(Prop::bind(move || props.locked.with(|l| l.contains(&at.get()))))
                        .variant(Prop::bind(move || match props.variant.get() { AccessZoneControlVariant::Fill => SwitchVariant::Fill, AccessZoneControlVariant::Dot => SwitchVariant::Dot }))
                        .on_change(move |v: &bool| cx.emit(AccessZoneControlEvent::Lock(at.get_untracked(), *v)))
                )
        })
    })
}
