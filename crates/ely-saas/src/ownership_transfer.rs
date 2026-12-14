//! 1101 OwnershipTransfer: handing a workspace to a new owner: the person chosen, a warning of what changes, the workspace's name typed to confirm, and a key held to transfer. (compose 3f0af7ff)

use ely_nsh_base::{CalloutVariant, HoldButtonVariant, PanelVariant, Size, callout, hold_button, panel, radio_group, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OwnershipTransfer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OwnershipTransferProps {
    /// The workspace.
    #[prop(default)]
    pub workspace: Prop<SharedString>,
    /// The admins who can take it over.
    #[prop(default)]
    pub people: Prop<Vec<SharedString>>,
    /// A confirm or emergency hold key.
    #[prop(default)]
    pub variant: Prop<OwnershipTransferVariant>,
}

/// The looks of [`OwnershipTransfer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OwnershipTransferVariant {
    /// A confirm key.
    #[default]
    Confirm,
    /// An emergency key.
    Emergency,
}

/// What a [`OwnershipTransfer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OwnershipTransferEvent {
    /// Ownership was handed over.
    #[args(owner)]
    Transfer(u32),
}

/// handing a workspace to a new owner: the person chosen, a warning of what changes, the workspace's name typed to confirm, and a key held to transfer.
#[component]
pub fn OwnershipTransfer(props: OwnershipTransferProps, cx: Scope<OwnershipTransferEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let owner = signal(0u32);
            let typed = signal(String::new());
            panel().title(copy::OT_TITLE()).meta(props.workspace).variant(PanelVariant::Ruled)
                .child(
                    radio_group().label(copy::OT_TO()).items(props.people).value(Prop::bind(move || owner.get())).size(Size::Small).on_change(move |i: &u32| owner.set(*i))
                )
                .child(
                    callout().title(copy::OT_WARN()).body(copy::OT_WARN_BODY()).variant(CalloutVariant::Warning)
                )
                .child(
                    text_field().label(Prop::bind(move || SharedString::from(copy::OT_TYPE().replace("{name}", &props.workspace.get())))).size(Size::Small)
                        .invalid(Prop::bind(move || !typed.get().is_empty() && typed.get() != props.workspace.get().as_ref())).on_change(move |v: &String| typed.set(v.clone()))
                )
                .child(
                    hold_button().label(copy::OT_HOLD()).disabled(Prop::bind(move || typed.get() != props.workspace.get().as_ref()))
                        .variant(Prop::bind(move || match props.variant.get() { OwnershipTransferVariant::Confirm => HoldButtonVariant::Confirm, OwnershipTransferVariant::Emergency => HoldButtonVariant::Emergency }))
                        .on_confirm(move || cx.emit(OwnershipTransferEvent::Transfer(owner.get())))
                )
        })
    })
}
