//! 1611 ResetDevice: a factory reset: a warning on what is lost, and a reset key that asks once more before it acts. (compose 7fde77d6)

use ely_nsh_base::{CalloutVariant, InlineConfirmVariant, StackVariant, callout, inline_confirm, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ResetDevice`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ResetDeviceProps {
    /// Danger or plain keys.
    #[prop(default)]
    pub variant: Prop<ResetDeviceVariant>,
}

/// The looks of [`ResetDevice`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ResetDeviceVariant {
    /// Danger keys.
    #[default]
    Danger,
    /// Plain keys.
    Plain,
}

/// What a [`ResetDevice`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ResetDeviceEvent {
    /// The reset was confirmed.
    Confirm,
    /// The reset was called off.
    Cancel,
}

/// a factory reset: a warning on what is lost, and a reset key that asks once more before it acts.
#[component]
pub fn ResetDevice(props: ResetDeviceProps, cx: Scope<ResetDeviceEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    callout().title(copy::RS_TITLE()).body(copy::RS_BODY()).variant(CalloutVariant::Warning)
                )
                .child(
                    inline_confirm().action(copy::RS_ACTION()).prompt(copy::RS_PROMPT()).confirm(copy::RS_CONFIRM()).cancel(copy::RS_CANCEL()).done(copy::RS_DONE())
                        .variant(Prop::bind(move || match props.variant.get() { ResetDeviceVariant::Danger => InlineConfirmVariant::Danger, ResetDeviceVariant::Plain => InlineConfirmVariant::Plain }))
                        .on_confirm(move || cx.emit(ResetDeviceEvent::Confirm))
                        .on_cancel(move || cx.emit(ResetDeviceEvent::Cancel))
                )
        })
    })
}
