//! 1017 ClassroomBooking: booking a room: the room from a menu, the day on a calendar, the period, the number of people, the equipment needed, and a key that books it once a room and day are set. (compose 0ca0a536)

use ely_nsh_base::{ButtonVariant, CalendarVariant, CheckboxGroupVariant, NumberFieldVariant, NumberRange, RadioGroupVariant, SelectItem, Size, StackVariant, button, calendar, checkbox_group, number_field, radio_group, select, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ClassroomBooking`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ClassroomBookingProps {
    /// The rooms that can be booked.
    #[prop(default)]
    pub rooms: Prop<Vec<SharedString>>,
    /// The periods already booked that day.
    #[prop(default)]
    pub taken: Prop<Vec<u32>>,
    /// Ruled or plain calendar.
    #[prop(default)]
    pub variant: Prop<ClassroomBookingVariant>,
}

/// The looks of [`ClassroomBooking`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ClassroomBookingVariant {
    /// A ruled calendar.
    #[default]
    Ruled,
    /// A plain calendar.
    Plain,
}

/// What a [`ClassroomBooking`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClassroomBookingEvent {
    /// Another day was chosen.
    #[args(day)]
    Day(String),
    /// A booking was asked for.
    #[args(room, day, period, people)]
    Book(u32, String, u32, f64),
}

/// booking a room: the room from a menu, the day on a calendar, the period, the number of people, the equipment needed, and a key that books it once a room and day are set.
#[component]
pub fn ClassroomBooking(props: ClassroomBookingProps, cx: Scope<ClassroomBookingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let room = signal(None::<u32>);
            let day = signal(String::new());
            let period = signal(0u32);
            let people = signal(20.0f64);
            stack().variant(StackVariant::Column)
                .child(
                    select().label(copy::CK_ROOM()).items(Prop::bind(move || props.rooms.get().into_iter().enumerate().map(|(i, r)| SelectItem::new(i.to_string(), r)).collect::<Vec<_>>())).placeholder(copy::CK_PICK()).clear(copy::CK_CLEAR()).size(Size::Small)
                        .on_change(move |v: &String| room.set(v.parse().ok()))
                )
                .child(
                    calendar().label(copy::CK_DAY()).controls(split(copy::CK_CONTROLS())).weekdays(split(copy::CK_WEEKDAYS())).months(split(copy::CK_MONTHS()))
                        .variant(Prop::bind(move || match props.variant.get() { ClassroomBookingVariant::Ruled => CalendarVariant::Ruled, ClassroomBookingVariant::Plain => CalendarVariant::Plain }))
                        .on_change(move |v: &String| { day.set(v.clone()); cx.emit(ClassroomBookingEvent::Day(v.clone())) })
                )
                .child(
                    radio_group().label(copy::CK_PERIOD()).items(split(copy::CK_PERIODS())).value(Prop::bind(move || period.get())).variant(RadioGroupVariant::Card).size(Size::Small)
                        .meta(Prop::bind(move || props.taken.with(|t| (0..split(copy::CK_PERIODS()).len() as u32).map(|i| SharedString::from(if t.contains(&i) { copy::CK_TAKEN() } else { SharedString::default() })).collect::<Vec<_>>())))
                        .on_change(move |i: &u32| period.set(*i))
                )
                .child(
                    number_field().label(copy::CK_PEOPLE()).value(Prop::bind(move || people.get())).range(NumberRange::new(1.0, 200.0, 1.0)).variant(NumberFieldVariant::Stepper).size(Size::Small).on_change(move |v: &f64| people.set(*v))
                )
                .child(
                    checkbox_group().label(copy::CK_KIT()).items(split(copy::CK_KIT_ITEMS())).variant(CheckboxGroupVariant::List).size(Size::Small)
                )
                .child(
                    button().label(copy::CK_BOOK()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || room.get().is_none() || day.with(|d| d.is_empty()) || props.taken.with(|t| t.contains(&period.get()))))
                        .on_press(move || { if let Some(r) = room.get() { cx.emit(ClassroomBookingEvent::Book(r, day.get(), period.get(), people.get())) } })
                )
        })
    })
}
