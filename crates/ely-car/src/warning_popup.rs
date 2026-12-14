//! 1631 WarningPopup: a vehicle warning that must be answered: what is wrong, what to do, and keys to acknowledge or be reminded later. (compose eaaaed5c)

use ely_nsh_base::{AlertDialogVariant, alert_dialog};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WarningPopup`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WarningPopupProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The warning.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// What to do.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// A confirm or danger dialog.
    #[prop(default)]
    pub variant: Prop<WarningPopupVariant>,
}

/// The looks of [`WarningPopup`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WarningPopupVariant {
    /// A confirm dialog.
    #[default]
    Confirm,
    /// A danger dialog.
    Danger,
}

/// What a [`WarningPopup`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WarningPopupEvent {
    /// The warning was acknowledged.
    Acknowledge,
    /// Remind later was pressed.
    Later,
}

/// a vehicle warning that must be answered: what is wrong, what to do, and keys to acknowledge or be reminded later.
#[component]
pub fn WarningPopup(props: WarningPopupProps, cx: Scope<WarningPopupEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            alert_dialog().open(props.open).title(props.title).body(props.body).confirm(copy::WP_OK()).cancel(copy::WP_LATER())
                .variant(Prop::bind(move || match props.variant.get() { WarningPopupVariant::Confirm => AlertDialogVariant::Confirm, WarningPopupVariant::Danger => AlertDialogVariant::Danger }))
                .on_confirm(move || cx.emit(WarningPopupEvent::Acknowledge)).on_cancel(move || cx.emit(WarningPopupEvent::Later))
        })
    })
}
