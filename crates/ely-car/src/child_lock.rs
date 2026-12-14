//! 1686 ChildLock: the child locks: a rocker for each rear door, and a switch that locks the rear windows. (compose eaaaed5c)

use ely_nsh_base::{PanelVariant, RockerSwitchVariant, StackVariant, panel, rocker_switch, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChildLock`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChildLockProps {
    /// The rear doors locked: 0 left, 1 right.
    #[prop(default)]
    pub doors: Prop<Vec<u32>>,
    /// The rear windows are locked.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Accent or ink rockers.
    #[prop(default)]
    pub variant: Prop<ChildLockVariant>,
}

/// The looks of [`ChildLock`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChildLockVariant {
    /// Accent rockers.
    #[default]
    Accent,
    /// Ink rockers.
    Ink,
}

/// What a [`ChildLock`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChildLockEvent {
    /// A door's lock was switched.
    #[args(door, locked)]
    Door(u32, bool),
    /// The window lock changed.
    #[args(locked)]
    Windows(bool),
}

/// the child locks: a rocker for each rear door, and a switch that locks the rear windows.
#[component]
pub fn ChildLock(props: ChildLockProps, cx: Scope<ChildLockEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let names = ely_nsh_base::copy::parts(copy::CK_DOORS()).into_iter().collect::<Vec<_>>();
            let door = move |i: u32| rocker_switch().label(names[i as usize].clone()).on(copy::CK_LOCKED()).off(copy::CK_FREE()).checked(Prop::bind(move || props.doors.with(|d| d.contains(&i))))
              .variant(Prop::bind(move || match props.variant.get() { ChildLockVariant::Accent => RockerSwitchVariant::Accent, ChildLockVariant::Ink => RockerSwitchVariant::Ink }))
              .on_change(move |v: &bool| cx.emit(ChildLockEvent::Door(i, *v)));
            panel().title(copy::CK_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            door(0)
                        )
                        .child(
                            door(1)
                        )
                )
                .child(
                    switch().label(copy::CK_WINDOWS()).on(copy::CK_LOCKED()).off(copy::CK_FREE()).checked(props.checked).on_change(move |v: &bool| cx.emit(ChildLockEvent::Windows(*v)))
                )
        })
    })
}
