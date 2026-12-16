//! 0587 BranchAppointment: booking a branch visit: the branch, what it is about, the day and a time within opening hours, and a note for the staff. (compose e926d1c2)

use ely_nsh_base::{FormVariant, RadioGroupVariant, SelectItem, Size, TextAreaVariant, TimePickerVariant, date_picker, form, radio_group, select, text_area, time_picker};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BranchAppointment`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BranchAppointmentProps {
    /// The branches.
    #[prop(default)]
    pub branches: Prop<Vec<SharedString>>,
    /// Opening and closing time, `09:00` and `17:00`.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<BranchAppointmentVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`BranchAppointment`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BranchAppointmentVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`BranchAppointment`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BranchAppointmentEvent {
    /// The visit was booked.
    #[args(branch, topic, date, time)]
    Book(u32, u32, String, String),
}

/// booking a branch visit: the branch, what it is about, the day and a time within opening hours, and a note for the staff.
#[component]
pub fn BranchAppointment(props: BranchAppointmentProps, cx: Scope<BranchAppointmentEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let branch = signal(Option::<SharedString>::None);
            let topic = signal(0u32);
            let date = signal(String::new());
            let time = signal(String::new());
            let note = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let items = move || props.branches.with(|b| b.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>());
            let hour = move |i: usize| props.hours.with(|h| h.get(i).cloned().unwrap_or_default());
            let missing = move || branch.with(Option::is_none) || date.with(String::is_empty) || time.with(String::is_empty);
            form().title(copy::BA_TITLE()).submit(copy::BA_BOOK())
                .invalid(Prop::bind(missing)).message(Prop::bind(move || SharedString::from(if missing() { copy::BA_MISSING() } else { SharedString::default() })))
                .variant(Prop::bind(move || match props.variant.get() { BranchAppointmentVariant::Sheet => FormVariant::Sheet, BranchAppointmentVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(BranchAppointmentEvent::Book(branch.with(|b| b.as_ref().and_then(|v| v.parse().ok()).unwrap_or_default()), topic.get(), date.get(), time.get())))
                .child(
                    select().label(copy::BA_BRANCH()).items(Prop::bind(items)).value(Prop::bind(move || branch.get())).placeholder(copy::BA_BRANCH_PICK()).size(props.size)
                        .on_change(move |v: &String| branch.set(Some(v.clone().into())))
                )
                .child(
                    radio_group().label(copy::BA_TOPIC()).items(split(copy::BA_TOPICS())).value(Prop::bind(move || topic.get())).variant(RadioGroupVariant::List).size(props.size)
                        .on_change(move |i: &u32| topic.set(*i))
                )
                .child(
                    date_picker().label(copy::BA_DATE()).value(Prop::bind(move || SharedString::from(date.get()))).keys(split(copy::BA_KEYS())).weekdays(split(copy::BA_WEEKDAYS())).months(split(copy::BA_MONTHS())).size(props.size)
                        .on_change(move |v: &String| date.set(v.clone()))
                )
                .child(
                    time_picker().label(copy::BA_TIME()).value(Prop::bind(move || SharedString::from(time.get()))).min(Prop::bind(move || hour(0))).max(Prop::bind(move || hour(1))).variant(TimePickerVariant::Box).size(props.size)
                        .on_change(move |v: &String| time.set(v.clone()))
                )
                .child(
                    text_area().label(copy::BA_NOTE()).placeholder(copy::BA_NOTE_HINT()).max(200).variant(TextAreaVariant::Fixed).value(Prop::bind(move || SharedString::from(note.get())))
                        .on_change(move |v: &String| note.set(v.clone()))
                )
        })
    })
}
