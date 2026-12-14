//! 0841 AppointmentCard: a booked appointment: the doctor and place, the time, a countdown to it, and keys to reschedule, cancel or get directions. (compose 3d84b62d)

use ely_nsh_base::{CardVariant, CountdownVariant, Size, button_group, card, countdown};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AppointmentCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AppointmentCardProps {
    /// Who it is with.
    #[prop(default)]
    pub doctor: Prop<SharedString>,
    /// Where.
    #[prop(default)]
    pub place: Prop<SharedString>,
    /// The time, one line.
    #[prop(default)]
    pub when: Prop<SharedString>,
    /// The moment, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub at: Prop<f64>,
    /// Outline or rail card.
    #[prop(default)]
    pub variant: Prop<AppointmentCardVariant>,
}

/// The looks of [`AppointmentCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AppointmentCardVariant {
    /// An outline card.
    #[default]
    Outline,
    /// A rail card.
    Rail,
}

/// What a [`AppointmentCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AppointmentCardEvent {
    /// Reschedule (0), cancel (1) or directions (2) was pressed.
    #[args(key)]
    Action(u32),
}

/// a booked appointment: the doctor and place, the time, a countdown to it, and keys to reschedule, cancel or get directions.
#[component]
pub fn AppointmentCard(props: AppointmentCardProps, cx: Scope<AppointmentCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.doctor).body(props.place).meta(props.when)
                .variant(Prop::bind(move || match props.variant.get() { AppointmentCardVariant::Outline => CardVariant::Outline, AppointmentCardVariant::Rail => CardVariant::Rail }))
                .child(
                    countdown().label(copy::AP_IN()).target(props.at).units(split(copy::AP_UNITS())).done(copy::AP_NOW()).variant(CountdownVariant::Inline).size(Size::Small)
                )
                .child(
                    button_group().label(copy::AP_ACTIONS()).items(split(copy::AP_KEYS())).size(Size::Small).on_press(move |i: &u32| cx.emit(AppointmentCardEvent::Action(*i)))
                )
        })
    })
}
