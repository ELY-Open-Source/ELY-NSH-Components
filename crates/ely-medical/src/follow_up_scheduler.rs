//! 0854 FollowUpScheduler: booking a follow-up: how soon, as one week to three months, the clinician's week with the open times, and a key to book the one picked. (compose 3d84b62d)

use ely_nsh_base::{ButtonVariant, StackVariant, WeekViewVariant, button, segmented_control, stack, week_view};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FollowUpScheduler`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FollowUpSchedulerProps {
    /// The first day of the week shown, `2026-12-14`.
    #[prop(default)]
    pub start: Prop<SharedString>,
    /// The open times: day from start, from, to, clinician, room.
    #[prop(default)]
    pub open: Prop<Vec<Vec<SharedString>>>,
    /// A week or a day.
    #[prop(default)]
    pub variant: Prop<FollowUpSchedulerVariant>,
}

/// The looks of [`FollowUpScheduler`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FollowUpSchedulerVariant {
    /// A week.
    #[default]
    Week,
    /// A day.
    Day,
}

/// What a [`FollowUpScheduler`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FollowUpSchedulerEvent {
    /// How soon was changed.
    #[args(soon)]
    Interval(u32),
    /// An open time was booked.
    #[args(slot)]
    Book(u32),
}

/// booking a follow-up: how soon, as one week to three months, the clinician's week with the open times, and a key to book the one picked.
#[component]
pub fn FollowUpScheduler(props: FollowUpSchedulerProps, cx: Scope<FollowUpSchedulerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let soon = signal(0u32);
            let slot = signal(None::<u32>);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::FU_SOON()).items(split(copy::FU_INTERVALS())).value(Prop::bind(move || soon.get())).on_change(move |i: &u32| { soon.set(*i); cx.emit(FollowUpSchedulerEvent::Interval(*i)) })
                )
                .child(
                    week_view().label(copy::FU_WEEK()).start(props.start).events(props.open).weekdays(split(copy::FU_WEEKDAYS())).now(copy::FU_NOW())
                        .variant(Prop::bind(move || match props.variant.get() { FollowUpSchedulerVariant::Week => WeekViewVariant::Week, FollowUpSchedulerVariant::Day => WeekViewVariant::Day }))
                        .on_select(move |i: &u32| slot.set(Some(*i)))
                )
                .child(
                    button().label(copy::FU_BOOK()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || slot.get().is_none())).on_press(move || { if let Some(i) = slot.get() { cx.emit(FollowUpSchedulerEvent::Book(i)) } })
                )
        })
    })
}
