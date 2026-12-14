//! 0717 PickupScheduler: booking a courier to collect: the day on a calendar, a time window, instructions for the driver, booked with one key. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, DatePickerVariant, RadioGroupVariant, Size, StackVariant, TextAreaVariant, button, date_picker, radio_group, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PickupScheduler`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PickupSchedulerProps {
    /// The collection windows on offer.
    #[prop(default)]
    pub windows: Prop<Vec<SharedString>>,
    /// Window rows or cards.
    #[prop(default)]
    pub variant: Prop<PickupSchedulerVariant>,
    /// The calendar's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`PickupScheduler`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PickupSchedulerVariant {
    /// Window rows.
    #[default]
    List,
    /// Window cards.
    Card,
}

/// What a [`PickupScheduler`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PickupSchedulerEvent {
    /// The pickup was booked.
    #[args(day, window, note)]
    Book(String, u32, String),
}

/// booking a courier to collect: the day on a calendar, a time window, instructions for the driver, booked with one key.
#[component]
pub fn PickupScheduler(props: PickupSchedulerProps, cx: Scope<PickupSchedulerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let day = signal(String::new());
            let window = signal(0u32);
            let note = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    date_picker().label(copy::PS_DAY()).keys(split(copy::PS_KEYS())).weekdays(split(copy::PS_WEEKDAYS())).months(split(copy::PS_MONTHS())).variant(DatePickerVariant::Single).size(props.size)
                        .on_change(move |d: &String| day.set(d.clone()))
                )
                .child(
                    radio_group().label(copy::PS_WINDOW()).items(props.windows).value(Prop::bind(move || window.get())).on_change(move |i: &u32| window.set(*i))
                        .variant(Prop::bind(move || match props.variant.get() { PickupSchedulerVariant::List => RadioGroupVariant::List, PickupSchedulerVariant::Card => RadioGroupVariant::Card }))
                )
                .child(
                    text_area().label(copy::PS_NOTE()).placeholder(copy::PS_NOTE_HINT()).max(200).variant(TextAreaVariant::Grow).on_change(move |v: &String| note.set(v.clone()))
                )
                .child(
                    button().label(copy::PS_BOOK()).variant(ButtonVariant::Primary).on_press(move || cx.emit(PickupSchedulerEvent::Book(day.get(), window.get(), note.get())))
                )
        })
    })
}
