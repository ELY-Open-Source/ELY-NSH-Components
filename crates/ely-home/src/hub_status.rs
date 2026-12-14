//! 1604 HubStatus: the hub: a lamp while it is online, its uptime, devices, CPU and memory, and a key held to restart it. (compose 7fde77d6)

use ely_nsh_base::{HoldButtonVariant, LedIndicatorVariant, Size, StackVariant, StatusBarVariant, hold_button, led_indicator, stack, status_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HubStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HubStatusProps {
    /// The hub is online.
    #[prop(default)]
    pub connected: Prop<bool>,
    /// The uptime, devices, CPU and memory, as shown.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// A bar or ink readout.
    #[prop(default)]
    pub variant: Prop<HubStatusVariant>,
}

/// The looks of [`HubStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HubStatusVariant {
    /// A bar.
    #[default]
    Bar,
    /// Ink.
    Ink,
}

/// What a [`HubStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HubStatusEvent {
    /// The hub was restarted.
    Restart,
}

/// the hub: a lamp while it is online, its uptime, devices, CPU and memory, and a key held to restart it.
#[component]
pub fn HubStatus(props: HubStatusProps, cx: Scope<HubStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    led_indicator().label(copy::HB_LABEL()).lit(props.connected).on(copy::HB_ONLINE()).off(copy::HB_OFFLINE()).variant(LedIndicatorVariant::Signal)
                )
                .child(
                    status_bar().label(copy::HB_LABEL()).items(split(copy::HB_ITEMS())).values(props.values)
                        .variant(Prop::bind(move || match props.variant.get() { HubStatusVariant::Bar => StatusBarVariant::Bar, HubStatusVariant::Ink => StatusBarVariant::Ink }))
                )
                .child(
                    hold_button().label(copy::HB_RESTART()).variant(HoldButtonVariant::Erase).size(Size::Small).on_confirm(move || cx.emit(HubStatusEvent::Restart))
                )
        })
    })
}
