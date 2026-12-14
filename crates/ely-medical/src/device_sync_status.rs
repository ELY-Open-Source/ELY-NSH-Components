//! 0925 DeviceSyncStatus: paired health devices: one picked, its battery, signal, sync lamp and last sync shown, and a key to sync it now. (compose 3d84b62d)

use ely_nsh_base::{BatteryGaugeVariant, LoadingButtonVariant, MonoReadoutVariant, StackVariant, StatusDotVariant, battery_gauge, loading_button, mono_readout, segmented_nav, signal_bars, stack, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeviceSyncStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeviceSyncStatusProps {
    /// The paired devices.
    #[prop(default)]
    pub devices: Prop<Vec<SharedString>>,
    /// Each one's charge, 0 to 1.
    #[prop(default)]
    pub battery: Prop<Vec<f64>>,
    /// Each one's signal bars, of 4.
    #[prop(default)]
    pub signal: Prop<Vec<u32>>,
    /// When each last synced.
    #[prop(default)]
    pub last: Prop<Vec<SharedString>>,
    /// A sync is running.
    #[prop(default)]
    pub running: Prop<bool>,
    /// Cells or a bar battery.
    #[prop(default)]
    pub variant: Prop<DeviceSyncStatusVariant>,
}

/// The looks of [`DeviceSyncStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeviceSyncStatusVariant {
    /// A cell battery.
    #[default]
    Cells,
    /// A bar battery.
    Bar,
}

/// What a [`DeviceSyncStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DeviceSyncStatusEvent {
    /// A sync was asked for.
    #[args(device)]
    Sync(u32),
}

/// paired health devices: one picked, its battery, signal, sync lamp and last sync shown, and a key to sync it now.
#[component]
pub fn DeviceSyncStatus(props: DeviceSyncStatusProps, cx: Scope<DeviceSyncStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            let pick = move |v: Vec<SharedString>| v.get(at.get() as usize).cloned().unwrap_or_default();
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::DY_DEVICES()).items(props.devices).current(Prop::bind(move || at.get())).on_change(move |i: &u32| at.set(*i))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            battery_gauge().label(copy::DY_BATTERY()).value(Prop::bind(move || props.battery.with(|b| b.get(at.get() as usize).copied().unwrap_or(0.0)) as f32)).labels(split(copy::DY_BATTERY_WORDS()))
                                .variant(Prop::bind(move || match props.variant.get() { DeviceSyncStatusVariant::Cells => BatteryGaugeVariant::Cells, DeviceSyncStatusVariant::Bar => BatteryGaugeVariant::Bar }))
                        )
                        .child(
                            signal_bars().label(copy::DY_SIGNAL()).value(Prop::bind(move || props.signal.with(|s| s.get(at.get() as usize).copied().unwrap_or(0)))).total(4).labels(split(copy::DY_SIGNAL_WORDS()))
                        )
                        .child(
                            status_dot().label(Prop::bind(move || SharedString::from(if props.running.get() { copy::DY_SYNCING() } else { copy::DY_IDLE() }))).variant(Prop::bind(move || if props.running.get() { StatusDotVariant::Busy } else { StatusDotVariant::Online }))
                        )
                )
                .child(
                    mono_readout().label(copy::DY_LAST()).value(Prop::bind(move || pick(props.last.get()))).variant(MonoReadoutVariant::Frame)
                )
                .child(
                    loading_button().label(copy::DY_SYNC()).loading(props.running).variant(LoadingButtonVariant::Primary).on_press(move || cx.emit(DeviceSyncStatusEvent::Sync(at.get())))
                )
        })
    })
}
