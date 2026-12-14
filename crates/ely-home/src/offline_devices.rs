//! 1609 OfflineDevices: the devices that stopped answering: a banner with how many and a key to try them all again, and each device with when it was last seen. (compose 7fde77d6)

use ely_nsh_base::{BannerVariant, ListVariant, Size, StackVariant, banner, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OfflineDevices`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OfflineDevicesProps {
    /// The offline devices.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// When each was last seen.
    #[prop(default)]
    pub seen: Prop<Vec<SharedString>>,
    /// A warning or info banner.
    #[prop(default)]
    pub variant: Prop<OfflineDevicesVariant>,
}

/// The looks of [`OfflineDevices`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OfflineDevicesVariant {
    /// A warning banner.
    #[default]
    Warning,
    /// An info banner.
    Info,
}

/// What a [`OfflineDevices`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OfflineDevicesEvent {
    /// Try again was pressed.
    Retry,
    /// A device was opened.
    #[args(index)]
    Select(u32),
}

/// the devices that stopped answering: a banner with how many and a key to try them all again, and each device with when it was last seen.
#[component]
pub fn OfflineDevices(props: OfflineDevicesProps, cx: Scope<OfflineDevicesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    banner().message(Prop::bind(move || SharedString::from(copy::OD_COUNT().replace("{n}", &props.names.with(|n| n.len()).to_string())))).action(copy::OD_RETRY()).dismiss("")
                        .variant(Prop::bind(move || match props.variant.get() { OfflineDevicesVariant::Warning => BannerVariant::Warning, OfflineDevicesVariant::Info => BannerVariant::Info }))
                        .on_action(move || cx.emit(OfflineDevicesEvent::Retry))
                )
                .child(
                    list().label(copy::OD_LABEL()).items(props.names).descriptions(props.seen).empty(copy::OD_EMPTY()).variant(ListVariant::Rows).size(Size::Small).on_select(move |i: &u32| cx.emit(OfflineDevicesEvent::Select(*i)))
                )
        })
    })
}
