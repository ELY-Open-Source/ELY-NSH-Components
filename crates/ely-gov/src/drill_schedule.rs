//! 2467 DrillSchedule: the drill schedule: planned drills by day with their time and place, and a key to plan another. (compose 13cd6e1b)

use ely_nsh_base::{AgendaViewVariant, ButtonVariant, PanelVariant, agenda_view, button, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DrillSchedule`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DrillScheduleProps {
    /// Each drill: date, from, to, title and place.
    #[prop(default)]
    pub drills: Prop<Vec<Vec<SharedString>>>,
    /// Ruled or compact days.
    #[prop(default)]
    pub variant: Prop<DrillScheduleVariant>,
}

/// The looks of [`DrillSchedule`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DrillScheduleVariant {
    /// Ruled days.
    #[default]
    Ruled,
    /// Compact days.
    Compact,
}

/// What a [`DrillSchedule`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DrillScheduleEvent {
    /// A drill was chosen.
    #[args(drill)]
    Select(u32),
    /// Plan was pressed.
    Plan,
}

/// the drill schedule: planned drills by day with their time and place, and a key to plan another.
#[component]
pub fn DrillSchedule(props: DrillScheduleProps, cx: Scope<DrillScheduleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::DS_TITLE()).meta(Prop::bind(move || SharedString::from(copy::DS_COUNT().replace("{n}", &props.drills.with(|d| d.len()).to_string())))).variant(PanelVariant::Inset)
                .child(
                    agenda_view().label(copy::DS_AGENDA()).events(props.drills).weekdays(split(copy::DS_WEEKDAYS())).months(split(copy::DS_MONTHS())).today(copy::DS_TODAY()).empty(copy::DS_NONE())
                        .variant(Prop::bind(move || match props.variant.get() { DrillScheduleVariant::Ruled => AgendaViewVariant::Ruled, DrillScheduleVariant::Compact => AgendaViewVariant::Compact }))
                        .on_select(move |i: &u32| cx.emit(DrillScheduleEvent::Select(*i)))
                )
                .child(
                    button().label(copy::DS_PLAN()).variant(ButtonVariant::Primary).on_press(move || cx.emit(DrillScheduleEvent::Plan))
                )
        })
    })
}
