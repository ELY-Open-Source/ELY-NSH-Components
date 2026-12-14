//! 1826 DayPlan: one day of the trip: the date as a title, the plans as blocks on an hour grid, and the day's walking and spend in a strip. (compose f117ead0)

use ely_nsh_base::{HeadingVariant, KpiStripVariant, StackVariant, WeekViewVariant, heading, kpi_strip, stack, week_view};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DayPlan`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DayPlanProps {
    /// The day, as shown.
    #[prop(default)]
    pub date: Prop<SharedString>,
    /// The day, `2026-12-09`.
    #[prop(default)]
    pub start: Prop<SharedString>,
    /// Each plan: day from start, from, to, title and detail.
    #[prop(default)]
    pub events: Prop<Vec<Vec<SharedString>>>,
    /// Walking, travel and spend, as shown.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// One day or the week.
    #[prop(default)]
    pub variant: Prop<DayPlanVariant>,
}

/// The looks of [`DayPlan`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DayPlanVariant {
    /// One day.
    #[default]
    Day,
    /// The week.
    Week,
}

/// one day of the trip: the date as a title, the plans as blocks on an hour grid, and the day's walking and spend in a strip.
#[component]
pub fn DayPlan(props: DayPlanProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.date).variant(HeadingVariant::Title)
                )
                .child(
                    kpi_strip().label(copy::DP_FIGURES()).items(split(copy::DP_ITEMS())).values(props.figures).variant(KpiStripVariant::Strip)
                )
                .child(
                    week_view().label(copy::DP_LABEL()).start(props.start).events(props.events).weekdays(split(copy::DP_WEEKDAYS())).now(copy::DP_NOW())
                        .variant(Prop::bind(move || match props.variant.get() { DayPlanVariant::Day => WeekViewVariant::Day, DayPlanVariant::Week => WeekViewVariant::Week }))
                )
        })
    })
}
