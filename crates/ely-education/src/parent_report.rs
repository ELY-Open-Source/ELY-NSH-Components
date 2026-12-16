//! 1039 ParentReport: a term report for a family: the student and term, the grade in each subject with effort, attendance on a gauge, the teacher's comment, and keys to download it or confirm it was read. (compose 06b0671c)

use ely_nsh_base::{BlockquoteVariant, DataTableVariant, GaugeChartVariant, HeadingVariant, Size, StackVariant, blockquote, button_group, data_table, gauge_chart, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ParentReport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ParentReportProps {
    /// The student.
    #[prop(default)]
    pub student: Prop<SharedString>,
    /// The term.
    #[prop(default)]
    pub term: Prop<SharedString>,
    /// Each subject: subject, grade, effort.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Attendance, 0 to 100.
    #[prop(default)]
    pub attendance: Prop<f64>,
    /// The teacher's comment.
    #[prop(default)]
    pub comment: Prop<SharedString>,
    /// Who wrote it.
    #[prop(default)]
    pub teacher: Prop<SharedString>,
    /// Arc or meter gauge.
    #[prop(default)]
    pub variant: Prop<ParentReportVariant>,
}

/// The looks of [`ParentReport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ParentReportVariant {
    /// An arc.
    #[default]
    Arc,
    /// A meter.
    Meter,
}

/// What a [`ParentReport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ParentReportEvent {
    /// Download (0) or confirm read (1) was pressed.
    #[args(key)]
    Action(u32),
}

/// a term report for a family: the student and term, the grade in each subject with effort, attendance on a gauge, the teacher's comment, and keys to download it or confirm it was read.
#[component]
pub fn ParentReport(props: ParentReportProps, cx: Scope<ParentReportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.student).index(props.term).variant(HeadingVariant::Title)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            data_table().label(copy::PRP_LABEL()).columns(split(copy::PRP_COLUMNS())).rows(props.rows).empty(copy::PRP_EMPTY()).sort(copy::PRP_SORT()).variant(DataTableVariant::Ledger).size(Size::Small)
                        )
                        .child(
                            gauge_chart().label(copy::PRP_ATTENDANCE()).value(props.attendance).max(100.0).unit(copy::PRP_PERCENT()).marks(split(copy::PRP_MARKS())).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { ParentReportVariant::Arc => GaugeChartVariant::Arc, ParentReportVariant::Meter => GaugeChartVariant::Meter }))
                        )
                )
                .child(
                    blockquote().text(props.comment).cite(props.teacher).variant(BlockquoteVariant::Mark)
                )
                .child(
                    button_group().label(copy::PRP_ACTIONS()).items(split(copy::PRP_KEYS())).on_press(move |i: &u32| cx.emit(ParentReportEvent::Action(*i)))
                )
        })
    })
}
