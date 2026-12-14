//! 1728 VehicleAlerts: the car's alerts behind a lamp key counting the unread ones, a list of each with its detail and time, to mark read or clear. (compose eaaaed5c)

use ely_nsh_base::{NotificationCenterVariant, notification_center};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VehicleAlerts`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VehicleAlertsProps {
    /// Each alert: title, detail, time.
    #[prop(default)]
    pub items: Prop<Vec<Vec<SharedString>>>,
    /// A panel or inline list.
    #[prop(default)]
    pub variant: Prop<VehicleAlertsVariant>,
}

/// The looks of [`VehicleAlerts`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VehicleAlertsVariant {
    /// A panel.
    #[default]
    Panel,
    /// Inline.
    Inline,
}

/// What a [`VehicleAlerts`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VehicleAlertsEvent {
    /// Mark all read was pressed.
    MarkAll,
    /// Clear was pressed.
    Clear,
}

/// the car's alerts behind a lamp key counting the unread ones, a list of each with its detail and time, to mark read or clear.
#[component]
pub fn VehicleAlerts(props: VehicleAlertsProps, cx: Scope<VehicleAlertsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            notification_center().label(copy::VA_LABEL()).open(copy::VA_OPEN()).title(copy::VA_TITLE()).actions(split(copy::VA_ACTIONS())).empty(copy::VA_EMPTY()).items(props.items)
                .variant(Prop::bind(move || match props.variant.get() { VehicleAlertsVariant::Panel => NotificationCenterVariant::Panel, VehicleAlertsVariant::Inline => NotificationCenterVariant::Inline }))
                .on_mark_all(move || cx.emit(VehicleAlertsEvent::MarkAll)).on_clear(move || cx.emit(VehicleAlertsEvent::Clear))
        })
    })
}
