//! 1834 CheckInReminder: time to check in: a notice for the flight with keys to check in or wait, its lamp while unread, and a countdown to when check-in opens. (compose f117ead0)

use ely_nsh_base::{CountdownVariant, NotificationVariant, StackVariant, countdown, notification, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CheckInReminder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CheckInReminderProps {
    /// The flight and when it leaves.
    #[prop(default)]
    pub flight: Prop<SharedString>,
    /// When check-in opens, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub opens: Prop<f64>,
    /// The notice is unread.
    #[prop(default)]
    pub lit: Prop<bool>,
    /// A card or a row.
    #[prop(default)]
    pub variant: Prop<CheckInReminderVariant>,
}

/// The looks of [`CheckInReminder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CheckInReminderVariant {
    /// A card.
    #[default]
    Card,
    /// A row.
    Row,
}

/// What a [`CheckInReminder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckInReminderEvent {
    /// 0 check in, 1 later.
    #[args(key)]
    Action(u32),
    /// It was dismissed.
    Dismiss,
}

/// time to check in: a notice for the flight with keys to check in or wait, its lamp while unread, and a countdown to when check-in opens.
#[component]
pub fn CheckInReminder(props: CheckInReminderProps, cx: Scope<CheckInReminderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    notification().title(copy::CI_TITLE()).body(props.flight).time(copy::CI_TIME()).actions(split(copy::CI_ACTIONS())).dismiss(copy::CI_DISMISS()).unread(copy::CI_UNREAD()).lit(props.lit)
                        .variant(Prop::bind(move || match props.variant.get() { CheckInReminderVariant::Card => NotificationVariant::Card, CheckInReminderVariant::Row => NotificationVariant::Row }))
                        .on_action(move |i: &u32| cx.emit(CheckInReminderEvent::Action(*i))).on_dismiss(move || cx.emit(CheckInReminderEvent::Dismiss))
                )
                .child(
                    countdown().label(copy::CI_OPENS()).target(props.opens).units(split(copy::CI_UNITS())).done(copy::CI_OPEN_NOW()).variant(CountdownVariant::Segments)
                )
        })
    })
}
