//! 1711 RemoteUnlock: locking from the phone: a lamp for the locks, a key held to lock or unlock, and how long ago that last happened. (compose eaaaed5c)

use ely_nsh_base::{HoldButtonVariant, LedIndicatorVariant, RelativeTimeVariant, Size, StackVariant, hold_button, led_indicator, relative_time, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RemoteUnlock`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RemoteUnlockProps {
    /// The car is locked.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// When the locks last changed, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub since: Prop<f64>,
    /// Inline or stamped time.
    #[prop(default)]
    pub variant: Prop<RemoteUnlockVariant>,
}

/// The looks of [`RemoteUnlock`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RemoteUnlockVariant {
    /// Inline time.
    #[default]
    Inline,
    /// A stamp.
    Stamp,
}

/// What a [`RemoteUnlock`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RemoteUnlockEvent {
    /// The key was held: true locks, false unlocks.
    #[args(lock)]
    Lock(bool),
}

/// locking from the phone: a lamp for the locks, a key held to lock or unlock, and how long ago that last happened.
#[component]
pub fn RemoteUnlock(props: RemoteUnlockProps, cx: Scope<RemoteUnlockEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    led_indicator().label(copy::RU_LOCKS()).lit(props.checked).on(copy::RU_LOCKED()).off(copy::RU_OPEN()).variant(LedIndicatorVariant::Signal).size(Size::Large)
                )
                .child(
                    hold_button().label(Prop::bind(move || SharedString::from(if props.checked.get() { copy::RU_UNLOCK() } else { copy::RU_LOCK() }))).variant(HoldButtonVariant::Confirm)
                        .on_confirm(move || cx.emit(RemoteUnlockEvent::Lock(!props.checked.get_untracked())))
                )
                .child(
                    relative_time().time(props.since).label(copy::RU_SINCE()).units(split(copy::RU_UNITS()))
                        .variant(Prop::bind(move || match props.variant.get() { RemoteUnlockVariant::Inline => RelativeTimeVariant::Inline, RemoteUnlockVariant::Stamp => RelativeTimeVariant::Stamp }))
                )
        })
    })
}
