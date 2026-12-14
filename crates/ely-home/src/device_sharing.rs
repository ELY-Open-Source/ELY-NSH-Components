//! 1610 DeviceSharing: who else can use a device, and a share sheet to give someone a link with view or control access. (compose 7fde77d6)

use ely_nsh_base::{AvatarGroupVariant, ShareSheetVariant, Size, StackVariant, avatar_group, share_sheet, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeviceSharing`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeviceSharingProps {
    /// The people who can use it.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The share link.
    #[prop(default)]
    pub link: Prop<SharedString>,
    /// The sheet is shown; the inline look ignores it.
    #[prop(default)]
    pub open: Prop<bool>,
    /// A sheet or inline.
    #[prop(default)]
    pub variant: Prop<DeviceSharingVariant>,
}

/// The looks of [`DeviceSharing`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeviceSharingVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Inline.
    Inline,
}

/// What a [`DeviceSharing`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DeviceSharingEvent {
    /// A target was chosen.
    #[args(target)]
    Share(u32),
    /// The access level changed.
    #[args(level)]
    Access(u32),
    /// The sheet asked to close.
    Close,
}

/// who else can use a device, and a share sheet to give someone a link with view or control access.
#[component]
pub fn DeviceSharing(props: DeviceSharingProps, cx: Scope<DeviceSharingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    avatar_group().names(props.names).label(copy::DH_PEOPLE()).max(4).overflow(copy::DH_OVERFLOW()).more(copy::DH_MORE()).variant(AvatarGroupVariant::Row).size(Size::Small)
                )
                .child(
                    share_sheet().title(copy::DH_TITLE()).open(props.open).targets(split(copy::DH_TARGETS())).link(props.link).labels(split(copy::DH_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { DeviceSharingVariant::Sheet => ShareSheetVariant::Sheet, DeviceSharingVariant::Inline => ShareSheetVariant::Inline }))
                        .on_share(move |i: &u32| cx.emit(DeviceSharingEvent::Share(*i)))
                        .on_access(move |i: &u32| cx.emit(DeviceSharingEvent::Access(*i)))
                        .on_close(move || cx.emit(DeviceSharingEvent::Close))
                )
        })
    })
}
