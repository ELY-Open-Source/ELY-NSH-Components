//! 0583 TrustedDevicesList: the devices trusted to sign in, each with when it was last seen, this one tagged; a picked one removed after a confirm. (compose 4b766c6f)

use ely_nsh_base::{InlineConfirmVariant, ListVariant, Size, StackVariant, TagVariant, inline_confirm, list, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrustedDevicesList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrustedDevicesListProps {
    /// The trusted devices.
    #[prop(default)]
    pub devices: Prop<Vec<SharedString>>,
    /// When each was last seen, as the caller writes it.
    #[prop(default)]
    pub seen: Prop<Vec<SharedString>>,
    /// This device's index.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Plain or numbered rows.
    #[prop(default)]
    pub variant: Prop<TrustedDevicesListVariant>,
}

/// The looks of [`TrustedDevicesList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrustedDevicesListVariant {
    /// Plain rows.
    #[default]
    Rows,
    /// Numbered rows.
    Index,
}

/// What a [`TrustedDevicesList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TrustedDevicesListEvent {
    /// A device was removed.
    #[args(index)]
    Remove(u32),
}

/// the devices trusted to sign in, each with when it was last seen, this one tagged; a picked one removed after a confirm.
#[component]
pub fn TrustedDevicesList(props: TrustedDevicesListProps, cx: Scope<TrustedDevicesListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    list().label(copy::DV_LABEL()).items(props.devices).descriptions(props.seen).empty(copy::DV_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { TrustedDevicesListVariant::Rows => ListVariant::Rows, TrustedDevicesListVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| picked.set(*i))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            tag().variant(TagVariant::Rail).size(Size::Small)
                                .label(Prop::bind(move || SharedString::from(copy::DV_THIS().replace("{device}", &props.devices.with(|d| d.get(props.current.get() as usize).cloned().unwrap_or_default())))))
                        )
                        .child(
                            inline_confirm().action(copy::DV_REMOVE()).prompt(copy::DV_PROMPT()).confirm(copy::DV_YES()).cancel(copy::DV_NO()).done(copy::DV_REMOVED()).variant(InlineConfirmVariant::Danger)
                                .on_confirm(move || cx.emit(TrustedDevicesListEvent::Remove(picked.get())))
                        )
                )
        })
    })
}
