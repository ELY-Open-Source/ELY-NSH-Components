//! 0735 DockScheduler: dock bookings for the week on a calendar, a door picked on a menu narrowing it, and a key to book a new slot. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, StackVariant, WeekViewVariant, button, dropdown_menu, stack, week_view};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DockScheduler`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DockSchedulerProps {
    /// The first day shown, as 2026-12-07.
    #[prop(default)]
    pub start: Prop<SharedString>,
    /// Each booking: day 0-6, from, to, carrier, door.
    #[prop(default)]
    pub bookings: Prop<Vec<Vec<SharedString>>>,
    /// The doors.
    #[prop(default)]
    pub doors: Prop<Vec<SharedString>>,
    /// A week or a day.
    #[prop(default)]
    pub variant: Prop<DockSchedulerVariant>,
}

/// The looks of [`DockScheduler`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DockSchedulerVariant {
    /// A week.
    #[default]
    Week,
    /// A day.
    Day,
}

/// What a [`DockScheduler`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DockSchedulerEvent {
    /// A booking was opened.
    #[args(booking)]
    Open(u32),
    /// A new slot was asked for.
    Book,
}

/// dock bookings for the week on a calendar, a door picked on a menu narrowing it, and a key to book a new slot.
#[component]
pub fn DockScheduler(props: DockSchedulerProps, cx: Scope<DockSchedulerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let door = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = move || { let d = props.doors.with(|d| d.get(door.get() as usize).cloned().unwrap_or_default());
                props.bookings.with(|b| b.iter().enumerate().filter(|(_, r)| r.get(4) == Some(&d)).map(|(i, _)| i).collect::<Vec<_>>()) };
            stack().variant(StackVariant::Column)
                .child(
                    dropdown_menu().label(copy::DS_DOOR()).trigger(copy::DS_PICK()).items(props.doors).value(Prop::bind(move || door.get())).checked(copy::DS_CHECKED()).on_change(move |i: &u32| door.set(*i))
                )
                .child(
                    week_view().label(copy::DS_LABEL()).start(props.start).weekdays(split(copy::DS_WEEKDAYS())).now(copy::DS_NOW())
                        .events(Prop::bind(move || props.bookings.with(|b| shown().into_iter().map(|i| b[i].iter().take(4).cloned().chain(std::iter::once(b[i].get(4).cloned().unwrap_or_default())).collect::<Vec<_>>()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { DockSchedulerVariant::Week => WeekViewVariant::Week, DockSchedulerVariant::Day => WeekViewVariant::Day }))
                        .on_select(move |i: &u32| if let Some(&at) = shown().get(*i as usize) { cx.emit(DockSchedulerEvent::Open(at as u32)) })
                )
                .child(
                    button().label(copy::DS_BOOK()).variant(ButtonVariant::Outline).on_press(move || cx.emit(DockSchedulerEvent::Book))
                )
        })
    })
}
