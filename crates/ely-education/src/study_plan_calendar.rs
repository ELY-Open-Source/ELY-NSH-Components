//! 1043 StudyPlanCalendar: a learner's study plan for the week: hours planned against the goal on a lamp bar, the study blocks on the week, and keys to add a block or let the plan fill the week. (compose 06b0671c)

use ely_nsh_base::{LedBarVariant, Size, StackVariant, WeekViewVariant, button_group, led_bar, stack, week_view};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StudyPlanCalendar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StudyPlanCalendarProps {
    /// The first day shown, `2026-12-14`.
    #[prop(default)]
    pub start: Prop<SharedString>,
    /// Each block: day, from, to, subject, task.
    #[prop(default)]
    pub blocks: Prop<Vec<Vec<SharedString>>>,
    /// Hours the learner aims for.
    #[prop(default)]
    pub goal: Prop<f64>,
    /// Week or day.
    #[prop(default)]
    pub variant: Prop<StudyPlanCalendarVariant>,
}

/// The looks of [`StudyPlanCalendar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StudyPlanCalendarVariant {
    /// The week.
    #[default]
    Week,
    /// One day.
    Day,
}

/// What a [`StudyPlanCalendar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StudyPlanCalendarEvent {
    /// A block was opened.
    #[args(block)]
    Select(u32),
    /// Add block (0) or fill the week (1) was pressed.
    #[args(key)]
    Action(u32),
}

/// a learner's study plan for the week: hours planned against the goal on a lamp bar, the study blocks on the week, and keys to add a block or let the plan fill the week.
#[component]
pub fn StudyPlanCalendar(props: StudyPlanCalendarProps, cx: Scope<StudyPlanCalendarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let mins = |t: &str| t.split_once(':').and_then(|(h, m)| Some(h.parse::<f64>().ok()? * 60.0 + m.parse::<f64>().ok()?)).unwrap_or(0.0);
            let hours = move || props.blocks.with(|b| b.iter().map(|r| (mins(r.get(2).map(|x| x.as_ref()).unwrap_or("")) - mins(r.get(1).map(|x| x.as_ref()).unwrap_or(""))).max(0.0)).sum::<f64>() / 60.0);
            stack().variant(StackVariant::Column)
                .child(
                    led_bar().label(copy::SP2_PLANNED()).value(Prop::bind(move || (hours() / props.goal.get().max(1.0)).min(1.0) as f32)).segments(14).variant(LedBarVariant::Block)
                        .readout(Prop::bind(move || SharedString::from(copy::SP2_READOUT().replace("{h}", &format!("{:.1}", hours())).replace("{goal}", &format!("{:.0}", props.goal.get())))))
                )
                .child(
                    week_view().label(copy::SP2_LABEL()).start(props.start).events(props.blocks).weekdays(split(copy::SP2_WEEKDAYS())).now(copy::SP2_NOW())
                        .variant(Prop::bind(move || match props.variant.get() { StudyPlanCalendarVariant::Week => WeekViewVariant::Week, StudyPlanCalendarVariant::Day => WeekViewVariant::Day }))
                        .on_select(move |i: &u32| cx.emit(StudyPlanCalendarEvent::Select(*i)))
                )
                .child(
                    button_group().label(copy::SP2_ACTIONS()).items(split(copy::SP2_KEYS())).size(Size::Small).on_press(move |i: &u32| cx.emit(StudyPlanCalendarEvent::Action(*i)))
                )
        })
    })
}
