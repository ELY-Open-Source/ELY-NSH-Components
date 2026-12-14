//! 1717 MaintenanceSchedule: the service plan as a path: each service with what it covers and when it falls due, the next one marked. (compose eaaaed5c)

use ely_nsh_base::{HeadingVariant, StackVariant, StepsNavVariant, heading, stack, steps_nav};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MaintenanceSchedule`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MaintenanceScheduleProps {
    /// The services, in order.
    #[prop(default)]
    pub services: Prop<Vec<SharedString>>,
    /// What each covers and when it falls due.
    #[prop(default)]
    pub due: Prop<Vec<SharedString>>,
    /// The next service.
    #[prop(default)]
    pub next: Prop<u32>,
    /// A column or row.
    #[prop(default)]
    pub variant: Prop<MaintenanceScheduleVariant>,
}

/// The looks of [`MaintenanceSchedule`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MaintenanceScheduleVariant {
    /// A column.
    #[default]
    Column,
    /// A row.
    Row,
}

/// What a [`MaintenanceSchedule`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MaintenanceScheduleEvent {
    /// A service was picked.
    #[args(service)]
    Pick(u32),
}

/// the service plan as a path: each service with what it covers and when it falls due, the next one marked.
#[component]
pub fn MaintenanceSchedule(props: MaintenanceScheduleProps, cx: Scope<MaintenanceScheduleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::MN_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    steps_nav().label(copy::MN_TITLE()).steps(props.services).descriptions(props.due).current(props.next).step(copy::MN_STEP()).done(copy::MN_DONE())
                        .variant(Prop::bind(move || match props.variant.get() { MaintenanceScheduleVariant::Column => StepsNavVariant::Column, MaintenanceScheduleVariant::Row => StepsNavVariant::Row }))
                        .on_change(move |i: &u32| cx.emit(MaintenanceScheduleEvent::Pick(*i)))
                )
        })
    })
}
