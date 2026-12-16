//! 1002 DifferentiationGroups: sorting a class by need: each student placed by mastery and pace on a chart, the support, core and stretch groups as columns to move students between, and a key that regroups them by score. (compose 06b0671c)

use ely_nsh_base::{ButtonVariant, KanbanEvent, KanbanVariant, ScatterChartVariant, Size, StackVariant, button, kanban, scatter_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DifferentiationGroups`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DifferentiationGroupsProps {
    /// The students.
    #[prop(default)]
    pub students: Prop<Vec<SharedString>>,
    /// Each student's mastery and pace, as x, y pairs.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// Each student's group: support, core, stretch.
    #[prop(default)]
    pub groups: Prop<Vec<u32>>,
    /// Board or lanes.
    #[prop(default)]
    pub variant: Prop<DifferentiationGroupsVariant>,
}

/// The looks of [`DifferentiationGroups`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DifferentiationGroupsVariant {
    /// A board.
    #[default]
    Board,
    /// Lanes.
    Lanes,
}

/// What a [`DifferentiationGroups`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DifferentiationGroupsEvent {
    /// A student was moved.
    #[args(student, group)]
    Move(u32, u32),
    /// Regrouping by score was asked for.
    Regroup,
}

/// sorting a class by need: each student placed by mastery and pace on a chart, the support, core and stretch groups as columns to move students between, and a key that regroups them by score.
#[component]
pub fn DifferentiationGroups(props: DifferentiationGroupsProps, cx: Scope<DifferentiationGroupsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    scatter_chart().label(copy::DG_CHART()).series(split(copy::DG_SERIES())).points(props.points).units(split(copy::DG_UNITS())).variant(ScatterChartVariant::Scatter)
                )
                .child(
                    kanban().label(copy::DG_LABEL()).columns(split(copy::DG_GROUPS())).cards(props.students).lanes(props.groups).add("").shift(copy::DG_SHIFT()).empty(copy::DG_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { DifferentiationGroupsVariant::Board => KanbanVariant::Board, DifferentiationGroupsVariant::Lanes => KanbanVariant::Lanes }))
                        .on_move(move |e: &KanbanEvent| { if let KanbanEvent::Move(s, g) = e { cx.emit(DifferentiationGroupsEvent::Move(*s, *g)) } })
                )
                .child(
                    button().label(copy::DG_REGROUP()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(DifferentiationGroupsEvent::Regroup))
                )
        })
    })
}
