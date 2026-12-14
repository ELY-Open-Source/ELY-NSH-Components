//! 0988 TeacherDashboard: a teacher's day at a glance: classes, students, work to mark and the average on a strip, today's lessons on an agenda, and the students who need attention with the reason. (compose 0ca0a536)

use ely_nsh_base::{AgendaViewVariant, KpiStripVariant, ListVariant, StackVariant, agenda_view, kpi_strip, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TeacherDashboard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TeacherDashboardProps {
    /// Classes, students, to mark and average.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Today's lessons: date, from, to, class, room.
    #[prop(default)]
    pub lessons: Prop<Vec<Vec<SharedString>>>,
    /// Students who need attention.
    #[prop(default)]
    pub students: Prop<Vec<SharedString>>,
    /// Why each needs attention.
    #[prop(default)]
    pub reasons: Prop<Vec<SharedString>>,
    /// Ruled or compact agenda.
    #[prop(default)]
    pub variant: Prop<TeacherDashboardVariant>,
}

/// The looks of [`TeacherDashboard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TeacherDashboardVariant {
    /// Ruled.
    #[default]
    Ruled,
    /// Compact.
    Compact,
}

/// What a [`TeacherDashboard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TeacherDashboardEvent {
    /// A lesson was opened.
    #[args(lesson)]
    Lesson(u32),
    /// A student was opened.
    #[args(student)]
    Student(u32),
}

/// a teacher's day at a glance: classes, students, work to mark and the average on a strip, today's lessons on an agenda, and the students who need attention with the reason.
#[component]
pub fn TeacherDashboard(props: TeacherDashboardProps, cx: Scope<TeacherDashboardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::TD_TODAY()).items(split(copy::TD_ITEMS())).values(props.values).variant(KpiStripVariant::Ink)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            agenda_view().label(copy::TD_LESSONS()).events(props.lessons).weekdays(split(copy::TD_WEEKDAYS())).months(split(copy::TD_MONTHS())).today(copy::TD_TODAY_TAG()).empty(copy::TD_NO_LESSONS())
                                .variant(Prop::bind(move || match props.variant.get() { TeacherDashboardVariant::Ruled => AgendaViewVariant::Ruled, TeacherDashboardVariant::Compact => AgendaViewVariant::Compact }))
                                .on_select(move |i: &u32| cx.emit(TeacherDashboardEvent::Lesson(*i)))
                        )
                        .child(
                            list().label(copy::TD_ATTENTION()).items(props.students).descriptions(props.reasons).empty(copy::TD_ALL_WELL()).variant(ListVariant::Rows)
                                .on_select(move |i: &u32| cx.emit(TeacherDashboardEvent::Student(*i)))
                        )
                )
        })
    })
}
