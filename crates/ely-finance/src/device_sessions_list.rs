//! 0468 DeviceSessionsList: devices signed in to the account with where and when each was last seen, every other one signed out after a confirm. (compose b5d59089)

use ely_nsh_base::{InlineConfirmVariant, ListVariant, Size, StackVariant, inline_confirm, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeviceSessionsList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeviceSessionsListProps {
    /// Device names, this device first.
    #[prop(default)]
    pub devices: Prop<Vec<SharedString>>,
    /// Location and last seen per device.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Rows or numbered.
    #[prop(default)]
    pub variant: Prop<DeviceSessionsListVariant>,
    /// The row height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`DeviceSessionsList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeviceSessionsListVariant {
    /// Plain rows.
    #[default]
    Rows,
    /// Numbered rows.
    Index,
}

/// What a [`DeviceSessionsList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DeviceSessionsListEvent {
    /// A device was opened.
    #[args(index)]
    Select(u32),
    /// Every other session was signed out.
    SignOutOthers,
}

/// devices signed in to the account with where and when each was last seen, every other one signed out after a confirm.
#[component]
pub fn DeviceSessionsList(props: DeviceSessionsListProps, cx: Scope<DeviceSessionsListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column).size(props.size)
                .child(
                    list().label(copy::DV_TITLE()).items(props.devices).descriptions(props.details).empty(copy::DV_EMPTY()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { DeviceSessionsListVariant::Rows => ListVariant::Rows, DeviceSessionsListVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| cx.emit(DeviceSessionsListEvent::Select(*i)))
                )
                .child(
                    inline_confirm().action(copy::DV_SIGN_OUT()).prompt(copy::DV_PROMPT()).confirm(copy::DV_YES()).cancel(copy::DV_NO()).done(copy::DV_DONE()).variant(InlineConfirmVariant::Danger).size(props.size)
                        .on_confirm(move || cx.emit(DeviceSessionsListEvent::SignOutOthers))
                )
        })
    })
}
