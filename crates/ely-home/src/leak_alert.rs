//! 1550 LeakAlert: water found: a warning with where, a key to shut the main valve, and the valve's state. (compose 7fde77d6)

use ely_nsh_base::{BannerVariant, StackVariant, banner, power_toggle, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LeakAlert`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LeakAlertProps {
    /// Where water was found.
    #[prop(default)]
    pub room: Prop<SharedString>,
    /// The main valve is open.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Warning or info banner.
    #[prop(default)]
    pub variant: Prop<LeakAlertVariant>,
}

/// The looks of [`LeakAlert`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LeakAlertVariant {
    /// A warning banner.
    #[default]
    Warning,
    /// An info banner.
    Info,
}

/// What a [`LeakAlert`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LeakAlertEvent {
    /// The main valve was opened or shut.
    #[args(open)]
    Valve(bool),
    /// The warning was dismissed.
    Dismiss,
}

/// water found: a warning with where, a key to shut the main valve, and the valve's state.
#[component]
pub fn LeakAlert(props: LeakAlertProps, cx: Scope<LeakAlertEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let valve = signal(props.checked.get_untracked());
            effect(move || valve.set(props.checked.get()));
            stack().variant(StackVariant::Column)
                .child(
                    banner().message(Prop::bind(move || SharedString::from(copy::LA_FOUND().replace("{room}", &props.room.get())))).action(copy::LA_SHUT()).dismiss(copy::LA_DISMISS())
                        .variant(Prop::bind(move || match props.variant.get() { LeakAlertVariant::Warning => BannerVariant::Warning, LeakAlertVariant::Info => BannerVariant::Info }))
                        .on_action(move || { valve.set(false); cx.emit(LeakAlertEvent::Valve(false)) })
                        .on_dismiss(move || cx.emit(LeakAlertEvent::Dismiss))
                )
                .child(
                    power_toggle().label(copy::LA_VALVE()).on(copy::LA_OPEN()).off(copy::LA_CLOSED()).checked(Prop::bind(move || valve.get())).on_change(move |v: &bool| { valve.set(*v); cx.emit(LeakAlertEvent::Valve(*v)) })
                )
        })
    })
}
