//! 1208 OnCallSchedule: who is on call: the person on call now with their rotation, shifts this week and keys to message or page them, over the week's shifts. (compose 82517136)

use ely_nsh_base::{StackVariant, UserCardVariant, WeekViewVariant, stack, user_card, week_view};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OnCallSchedule`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OnCallScheduleProps {
    /// The first day shown, as 2026-12-07.
    #[prop(default)]
    pub start: Prop<SharedString>,
    /// Each shift: day from start, from, to, person, rotation.
    #[prop(default)]
    pub shifts: Prop<Vec<Vec<SharedString>>>,
    /// Who is on call now.
    #[prop(default)]
    pub current: Prop<SharedString>,
    /// Their rotation.
    #[prop(default)]
    pub rotation: Prop<SharedString>,
    /// A week or a day.
    #[prop(default)]
    pub variant: Prop<OnCallScheduleVariant>,
}

/// The looks of [`OnCallSchedule`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OnCallScheduleVariant {
    /// A week.
    #[default]
    Week,
    /// A day.
    Day,
}

/// What a [`OnCallSchedule`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OnCallScheduleEvent {
    /// A shift was opened.
    #[args(shift)]
    Shift(u32),
    /// A message to the person on call was asked for.
    Message,
    /// A page to the person on call was asked for.
    Page,
}

/// who is on call: the person on call now with their rotation, shifts this week and keys to message or page them, over the week's shifts.
#[component]
pub fn OnCallSchedule(props: OnCallScheduleProps, cx: Scope<OnCallScheduleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    user_card().name(props.current).bio(props.rotation).src("").stats(split(copy::OC_STATS())).labels(split(copy::OC_WORDS())).presence(0).variant(UserCardVariant::Card)
                        .values(Prop::bind(move || vec![SharedString::from(props.shifts.with(|s| s.iter().filter(|x| x.get(3) == Some(&props.current.get())).count()).to_string())]))
                        .on_message(move || cx.emit(OnCallScheduleEvent::Message))
                        .on_call(move || cx.emit(OnCallScheduleEvent::Page))
                )
                .child(
                    week_view().label(copy::OC_LABEL()).start(props.start).events(props.shifts).weekdays(split(copy::OC_WEEKDAYS())).now(copy::OC_NOW())
                        .variant(Prop::bind(move || match props.variant.get() { OnCallScheduleVariant::Week => WeekViewVariant::Week, OnCallScheduleVariant::Day => WeekViewVariant::Day }))
                        .on_select(move |i: &u32| cx.emit(OnCallScheduleEvent::Shift(*i)))
                )
        })
    })
}
