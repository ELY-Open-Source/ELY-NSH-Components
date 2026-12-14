//! 1510 LockControl: a door lock: a lamp for locked, the battery, and a key held down to lock or unlock. (compose 7fde77d6)

use ely_nsh_base::{BatteryGaugeVariant, HoldButtonVariant, LedIndicatorVariant, Size, StackVariant, battery_gauge, hold_button, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LockControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LockControlProps {
    /// The door.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The door is locked.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The lock's battery, 0 to 1.
    #[prop(default)]
    pub battery: Prop<f32>,
    /// Cells or bar battery.
    #[prop(default)]
    pub variant: Prop<LockControlVariant>,
}

/// The looks of [`LockControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LockControlVariant {
    /// A cell battery.
    #[default]
    Cells,
    /// A bar battery.
    Bar,
}

/// What a [`LockControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LockControlEvent {
    /// The door was locked or unlocked.
    #[args(locked)]
    Lock(bool),
}

/// a door lock: a lamp for locked, the battery, and a key held down to lock or unlock.
#[component]
pub fn LockControl(props: LockControlProps, cx: Scope<LockControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let locked = signal(props.checked.get_untracked());
            effect(move || locked.set(props.checked.get()));
            let key = dynamic(move || if locked.get() {
              hold_button().label(copy::LK_UNLOCK()).variant(HoldButtonVariant::Erase).on_confirm(move || { locked.set(false); cx.emit(LockControlEvent::Lock(false)) }).into_element()
            } else {
              hold_button().label(copy::LK_LOCK()).variant(HoldButtonVariant::Confirm).on_confirm(move || { locked.set(true); cx.emit(LockControlEvent::Lock(true)) }).into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(props.name).lit(Prop::bind(move || locked.get())).on(copy::LK_LOCKED()).off(copy::LK_OPEN()).variant(LedIndicatorVariant::Signal)
                        )
                        .child(
                            battery_gauge().label(copy::LK_BATTERY()).value(props.battery).labels(split(copy::LK_BATTERY_WORDS())).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { LockControlVariant::Cells => BatteryGaugeVariant::Cells, LockControlVariant::Bar => BatteryGaugeVariant::Bar }))
                        )
                )
                .child(
                    key
                )
        })
    })
}
