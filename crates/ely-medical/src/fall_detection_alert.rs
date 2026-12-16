//! 0930 FallDetectionAlert: a fall detected by a wearable: where and when as a notification with a key to call help now, a countdown to the automatic call, and a key held to say all is well. (compose 7c58d73b)

use ely_nsh_base::{CountdownVariant, HoldButtonVariant, NotificationVariant, Size, StackVariant, countdown, hold_button, notification, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FallDetectionAlert`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FallDetectionAlertProps {
    /// Where the fall happened.
    #[prop(default)]
    pub place: Prop<SharedString>,
    /// When.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// When help is called automatically, ms since the Unix epoch.
    #[prop(default)]
    pub target: Prop<f64>,
    /// A card or a row.
    #[prop(default)]
    pub variant: Prop<FallDetectionAlertVariant>,
}

/// The looks of [`FallDetectionAlert`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FallDetectionAlertVariant {
    /// A card.
    #[default]
    Card,
    /// A row.
    Row,
}

/// What a [`FallDetectionAlert`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FallDetectionAlertEvent {
    /// Help was called now.
    Call,
    /// The wearer said all is well.
    Okay,
}

/// a fall detected by a wearable: where and when as a notification with a key to call help now, a countdown to the automatic call, and a key held to say all is well.
#[component]
pub fn FallDetectionAlert(props: FallDetectionAlertProps, cx: Scope<FallDetectionAlertEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    notification().title(copy::FD_TITLE()).body(props.place).time(props.time).actions(vec![SharedString::from(copy::FD_CALL())]).unread(copy::FD_UNREAD()).lit(true)
                        .variant(Prop::bind(move || match props.variant.get() { FallDetectionAlertVariant::Card => NotificationVariant::Card, FallDetectionAlertVariant::Row => NotificationVariant::Row }))
                        .on_action(move |_: &u32| cx.emit(FallDetectionAlertEvent::Call))
                )
                .child(
                    countdown().label(copy::FD_AUTO()).target(props.target).units(split(copy::FD_UNITS())).done(copy::FD_CALLING()).variant(CountdownVariant::Segments)
                )
                .child(
                    hold_button().label(copy::FD_OK()).variant(HoldButtonVariant::Confirm).size(Size::Large).on_confirm(move || cx.emit(FallDetectionAlertEvent::Okay))
                )
        })
    })
}
