//! 0850 VisitReminder: a reminder of a coming visit: what and when, what to bring, keys to confirm or reschedule, and a switch for an earlier reminder. (compose 3d84b62d)

use ely_nsh_base::{NotificationVariant, StackVariant, notification, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VisitReminder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VisitReminderProps {
    /// The visit: doctor and time.
    #[prop(default)]
    pub visit: Prop<SharedString>,
    /// What to bring or do first.
    #[prop(default)]
    pub bring: Prop<SharedString>,
    /// When the reminder came.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// A card or a row.
    #[prop(default)]
    pub variant: Prop<VisitReminderVariant>,
}

/// The looks of [`VisitReminder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VisitReminderVariant {
    /// A card.
    #[default]
    Card,
    /// A row.
    Row,
}

/// What a [`VisitReminder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VisitReminderEvent {
    /// Confirm (0) or reschedule (1) was pressed.
    #[args(key)]
    Action(u32),
    /// The earlier reminder was switched.
    #[args(on)]
    Early(bool),
    /// It was dismissed.
    Dismiss,
}

/// a reminder of a coming visit: what and when, what to bring, keys to confirm or reschedule, and a switch for an earlier reminder.
#[component]
pub fn VisitReminder(props: VisitReminderProps, cx: Scope<VisitReminderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    notification().title(props.visit).body(props.bring).time(props.time).actions(split(copy::VR_KEYS())).dismiss(copy::VR_DISMISS()).unread(copy::VR_UNREAD()).lit(true)
                        .variant(Prop::bind(move || match props.variant.get() { VisitReminderVariant::Card => NotificationVariant::Card, VisitReminderVariant::Row => NotificationVariant::Row }))
                        .on_action(move |i: &u32| cx.emit(VisitReminderEvent::Action(*i))).on_dismiss(move || cx.emit(VisitReminderEvent::Dismiss))
                )
                .child(
                    switch().label(copy::VR_EARLY()).on(copy::VR_ON()).off(copy::VR_OFF()).on_change(move |b: &bool| cx.emit(VisitReminderEvent::Early(*b)))
                )
        })
    })
}
