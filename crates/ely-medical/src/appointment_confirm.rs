//! 0840 AppointmentConfirm: the last look before booking: doctor, time, place and reason set out, a reason line to add, a switch for a reminder, and keys to confirm or go back. (compose 7c58d73b)

use ely_nsh_base::{ButtonGroupVariant, DescriptionListVariant, PanelVariant, button_group, description_list, panel, switch, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AppointmentConfirm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AppointmentConfirmProps {
    /// Doctor, time, place, visit kind.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<AppointmentConfirmVariant>,
}

/// The looks of [`AppointmentConfirm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AppointmentConfirmVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`AppointmentConfirm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AppointmentConfirmEvent {
    /// The booking was confirmed.
    #[args(reason, reminder)]
    Confirm(String, bool),
    /// Going back was asked for.
    Back,
}

/// the last look before booking: doctor, time, place and reason set out, a reason line to add, a switch for a reminder, and keys to confirm or go back.
#[component]
pub fn AppointmentConfirm(props: AppointmentConfirmProps, cx: Scope<AppointmentConfirmEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let reason = signal(String::new());
            let remind = signal(true);
            panel().title(copy::AC_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    description_list().title(copy::AC_DETAILS()).terms(split(copy::AC_TERMS())).details(props.details)
                        .variant(Prop::bind(move || match props.variant.get() { AppointmentConfirmVariant::Rows => DescriptionListVariant::Rows, AppointmentConfirmVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    text_field().label(copy::AC_REASON()).placeholder(copy::AC_REASON_HINT()).on_change(move |v: &String| reason.set(v.clone()))
                )
                .child(
                    switch().label(copy::AC_REMIND()).hint(copy::AC_REMIND_HINT()).on(copy::AC_ON()).off(copy::AC_OFF()).checked(Prop::bind(move || remind.get())).on_change(move |b: &bool| remind.set(*b))
                )
                .child(
                    button_group().label(copy::AC_ACTIONS()).items(split(copy::AC_KEYS())).variant(ButtonGroupVariant::Primary)
                        .on_press(move |i: &u32| cx.emit(if *i == 0 { AppointmentConfirmEvent::Confirm(reason.get(), remind.get()) } else { AppointmentConfirmEvent::Back }))
                )
        })
    })
}
