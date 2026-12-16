//! 0848 RescheduleDialog: moving an appointment in a dialog: the current time shown, a new date and time picked, and keys to move it or keep it. (compose 7c58d73b)

use ely_nsh_base::{ButtonGroupVariant, DatePickerVariant, MonoReadoutVariant, button_group, date_picker, dialog, mono_readout, stack, time_picker};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RescheduleDialog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RescheduleDialogProps {
    /// The dialog is open.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The appointment as booked.
    #[prop(default)]
    pub current: Prop<SharedString>,
    /// The date first offered, `2026-12-09`.
    #[prop(default)]
    pub date: Prop<SharedString>,
    /// Date only or date and time box.
    #[prop(default)]
    pub variant: Prop<RescheduleDialogVariant>,
}

/// The looks of [`RescheduleDialog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RescheduleDialogVariant {
    /// Separate date and time.
    #[default]
    Split,
    /// One date-and-time box.
    Joined,
}

/// What a [`RescheduleDialog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RescheduleDialogEvent {
    /// The appointment was moved, `2026-12-09T09:30`.
    #[args(at)]
    Move(String),
    /// The dialog was closed.
    Close,
}

/// moving an appointment in a dialog: the current time shown, a new date and time picked, and keys to move it or keep it.
#[component]
pub fn RescheduleDialog(props: RescheduleDialogProps, cx: Scope<RescheduleDialogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let day = signal(String::new());
            effect(move || day.set(props.date.get().to_string()));
            let time = signal(String::from("09:00"));
            let at = move || if day.with(|d| d.contains('T')) { day.get() } else { format!("{}T{}", day.get(), time.get()) };
            let clock = dynamic(move || if props.variant.get() == RescheduleDialogVariant::Joined { stack().into_element() } else {
                time_picker().label(copy::RD_TIME()).value(SharedString::from(time.get())).min("07:00").max("19:00").on_change(move |t: &String| time.set(t.clone())).into_element()
            });
            dialog().open(props.open).title(copy::RD_TITLE()).on_close(move || cx.emit(RescheduleDialogEvent::Close))
                .child(
                    mono_readout().label(copy::RD_CURRENT()).value(props.current).variant(MonoReadoutVariant::Frame)
                )
                .child(
                    date_picker().label(copy::RD_DATE()).value(Prop::bind(move || SharedString::from(day.get()))).keys(split(copy::RD_KEYS())).weekdays(split(copy::RD_WEEKDAYS())).months(split(copy::RD_MONTHS()))
                        .variant(Prop::bind(move || match props.variant.get() { RescheduleDialogVariant::Split => DatePickerVariant::Single, RescheduleDialogVariant::Joined => DatePickerVariant::Time }))
                        .on_change(move |d: &String| day.set(d.clone()))
                )
                .child(
                    clock
                )
                .child(
                    button_group().label(copy::RD_ACTIONS()).items(split(copy::RD_BUTTONS())).variant(ButtonGroupVariant::Primary)
                        .on_press(move |i: &u32| cx.emit(if *i == 0 { RescheduleDialogEvent::Move(at()) } else { RescheduleDialogEvent::Close }))
                )
        })
    })
}
