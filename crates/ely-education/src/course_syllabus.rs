//! 0933 CourseSyllabus: a course's plan, week by week: the totals on a strip, then each week with its lessons and due work nested under it in an outline table. (compose 0ca0a536)

use ely_nsh_base::{HeadingVariant, KpiStripVariant, StackVariant, TreeTableVariant, heading, kpi_strip, stack, tree_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CourseSyllabus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CourseSyllabusProps {
    /// The course title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Each row: name, kind, due.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each row's depth: 0 for a week, 1 for what sits in it.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// Weeks, lessons and hours.
    #[prop(default)]
    pub totals: Prop<Vec<SharedString>>,
    /// Table or outline.
    #[prop(default)]
    pub variant: Prop<CourseSyllabusVariant>,
}

/// The looks of [`CourseSyllabus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CourseSyllabusVariant {
    /// A table.
    #[default]
    Table,
    /// An outline.
    Outline,
}

/// What a [`CourseSyllabus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CourseSyllabusEvent {
    /// A row was chosen.
    #[args(row)]
    Select(u32),
}

/// a course's plan, week by week: the totals on a strip, then each week with its lessons and due work nested under it in an outline table.
#[component]
pub fn CourseSyllabus(props: CourseSyllabusProps, cx: Scope<CourseSyllabusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.title).variant(HeadingVariant::Section)
                )
                .child(
                    kpi_strip().label(copy::SY_TOTALS_LABEL()).items(split(copy::SY_TOTALS())).values(props.totals).variant(KpiStripVariant::Ink)
                )
                .child(
                    tree_table().label(copy::SY_LABEL()).columns(split(copy::SY_COLUMNS())).rows(props.rows).depths(props.depths)
                        .variant(Prop::bind(move || match props.variant.get() { CourseSyllabusVariant::Table => TreeTableVariant::Table, CourseSyllabusVariant::Outline => TreeTableVariant::Outline }))
                        .on_select(move |i: &u32| cx.emit(CourseSyllabusEvent::Select(*i)))
                )
        })
    })
}
