//! 0776 AppointmentWindow: booking a delivery appointment: the day on a calendar, from and to times inside the site's hours, a window outside them refused, confirmed with a key. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, CalendarVariant, CalloutVariant, StackVariant, button, calendar, callout, stack, time_picker};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AppointmentWindow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AppointmentWindowProps {
    /// When the site opens, as 06:00.
    #[prop(default)]
    pub opens: Prop<SharedString>,
    /// When it closes.
    #[prop(default)]
    pub closes: Prop<SharedString>,
    /// A ruled or plain calendar.
    #[prop(default)]
    pub variant: Prop<AppointmentWindowVariant>,
}

/// The looks of [`AppointmentWindow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AppointmentWindowVariant {
    /// A ruled calendar.
    #[default]
    Ruled,
    /// A plain calendar.
    Plain,
}

/// What a [`AppointmentWindow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AppointmentWindowEvent {
    /// The appointment was confirmed.
    #[args(day, from, to)]
    Confirm(String, String, String),
}

/// booking a delivery appointment: the day on a calendar, from and to times inside the site's hours, a window outside them refused, confirmed with a key.
#[component]
pub fn AppointmentWindow(props: AppointmentWindowProps, cx: Scope<AppointmentWindowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let day = signal(String::new());
            let from = signal(String::new());
            let to = signal(String::new());
            effect(move || { from.set(props.opens.get().to_string()); to.set(props.closes.get().to_string()); });
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let bad = move || from.get() >= to.get();
            let refusal = dynamic(move || if bad() { callout().title(copy::AW_BAD()).body(copy::AW_BAD_BODY()).variant(CalloutVariant::Warning).into_element() } else { stack().into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    calendar().label(copy::AW_DAY()).controls(split(copy::AW_CONTROLS())).weekdays(split(copy::AW_WEEKDAYS())).months(split(copy::AW_MONTHS())).on_change(move |d: &String| day.set(d.clone()))
                        .variant(Prop::bind(move || match props.variant.get() { AppointmentWindowVariant::Ruled => CalendarVariant::Ruled, AppointmentWindowVariant::Plain => CalendarVariant::Plain }))
                )
                .child(
                    stack().variant(StackVariant::Fold)
                        .child(
                            time_picker().label(copy::AW_FROM()).value(Prop::bind(move || SharedString::from(from.get()))).min(props.opens).max(props.closes).on_change(move |t: &String| from.set(t.clone()))
                        )
                        .child(
                            time_picker().label(copy::AW_TO()).value(Prop::bind(move || SharedString::from(to.get()))).min(props.opens).max(props.closes).on_change(move |t: &String| to.set(t.clone()))
                        )
                )
                .child(
                    refusal
                )
                .child(
                    button().label(copy::AW_CONFIRM()).variant(ButtonVariant::Primary).disabled(Prop::bind(bad)).on_press(move || cx.emit(AppointmentWindowEvent::Confirm(day.get(), from.get(), to.get())))
                )
        })
    })
}
