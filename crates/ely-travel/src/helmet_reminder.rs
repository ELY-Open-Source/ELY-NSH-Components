//! 1785 HelmetReminder: a reminder to wear a helmet: a beacon on the start key with why, and a box to say one is on. (compose cd2e5442)

use ely_nsh_base::{CoachmarkVariant, StackVariant, checkbox, coachmark, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HelmetReminder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HelmetReminderProps {
    /// A helmet is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// A card or ink bubble.
    #[prop(default)]
    pub variant: Prop<HelmetReminderVariant>,
}

/// The looks of [`HelmetReminder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HelmetReminderVariant {
    /// A card bubble.
    #[default]
    Card,
    /// An ink bubble.
    Ink,
}

/// What a [`HelmetReminder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HelmetReminderEvent {
    /// The box changed.
    #[args(on)]
    Wearing(bool),
    /// The reminder was acknowledged.
    Dismiss,
}

/// a reminder to wear a helmet: a beacon on the start key with why, and a box to say one is on.
#[component]
pub fn HelmetReminder(props: HelmetReminderProps, cx: Scope<HelmetReminderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    coachmark().target(copy::HR_TARGET()).title(copy::HR_TITLE()).body(copy::HR_BODY()).dismiss(copy::HR_OK())
                        .variant(Prop::bind(move || match props.variant.get() { HelmetReminderVariant::Card => CoachmarkVariant::Card, HelmetReminderVariant::Ink => CoachmarkVariant::Ink }))
                        .on_dismiss(move || cx.emit(HelmetReminderEvent::Dismiss))
                )
                .child(
                    checkbox().label(copy::HR_WEARING()).hint(copy::HR_WEARING_HINT()).checked(props.checked).on_change(move |v: &bool| cx.emit(HelmetReminderEvent::Wearing(*v)))
                )
        })
    })
}
