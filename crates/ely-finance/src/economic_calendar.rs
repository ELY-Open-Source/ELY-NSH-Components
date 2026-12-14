//! 0433 EconomicCalendar: the week's macro releases placed by day and hour, impact levels filtered on chips. (compose b5d59089)

use ely_nsh_base::{ChipSelectVariant, Size, StackVariant, WeekViewVariant, chip_select, stack, week_view};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EconomicCalendar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EconomicCalendarProps {
    /// The week's first day, `YYYY-MM-DD`.
    #[prop(default)]
    pub start: Prop<SharedString>,
    /// Day index, start, end and title per release.
    #[prop(default)]
    pub releases: Prop<Vec<Vec<SharedString>>>,
    /// Week or day columns.
    #[prop(default)]
    pub variant: Prop<EconomicCalendarVariant>,
}

/// The looks of [`EconomicCalendar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EconomicCalendarVariant {
    /// Seven columns.
    #[default]
    Week,
    /// One day.
    Day,
}

/// What a [`EconomicCalendar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EconomicCalendarEvent {
    /// The impact filter changed.
    #[args(levels)]
    Impact(Vec<String>),
    /// A release was opened.
    #[args(index)]
    Select(u32),
}

/// the week's macro releases placed by day and hour, impact levels filtered on chips.
#[component]
pub fn EconomicCalendar(props: EconomicCalendarProps, cx: Scope<EconomicCalendarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    chip_select().label(copy::EV_IMPACT()).items(split(copy::EV_LEVELS())).variant(ChipSelectVariant::Accent).size(Size::Small)
                        .on_change(move |l: &Vec<String>| cx.emit(EconomicCalendarEvent::Impact(l.clone())))
                )
                .child(
                    week_view().label(copy::EV_TITLE()).start(props.start).events(props.releases).weekdays(split(copy::EV_WEEKDAYS())).now(copy::EV_NOW())
                        .variant(Prop::bind(move || match props.variant.get() { EconomicCalendarVariant::Week => WeekViewVariant::Week, EconomicCalendarVariant::Day => WeekViewVariant::Day }))
                        .on_select(move |i: &u32| cx.emit(EconomicCalendarEvent::Select(*i)))
                )
        })
    })
}
