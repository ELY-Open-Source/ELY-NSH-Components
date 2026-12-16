//! 0865 NursingTaskList: a nurse's tasks on a board of due, doing and done, each moved along as it goes, with the overdue count on a lamp. (compose 7c58d73b)

use ely_nsh_base::{BadgeVariant, KanbanEvent, KanbanVariant, StackVariant, badge, kanban, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NursingTaskList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NursingTaskListProps {
    /// The tasks: time, bed and what.
    #[prop(default)]
    pub tasks: Prop<Vec<SharedString>>,
    /// Each task's column: 0 due, 1 doing, 2 done.
    #[prop(default)]
    pub lanes: Prop<Vec<u32>>,
    /// How many are overdue.
    #[prop(default)]
    pub overdue: Prop<u32>,
    /// A board or lanes.
    #[prop(default)]
    pub variant: Prop<NursingTaskListVariant>,
}

/// The looks of [`NursingTaskList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NursingTaskListVariant {
    /// A board.
    #[default]
    Board,
    /// Lanes.
    Lanes,
}

/// What a [`NursingTaskList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NursingTaskListEvent {
    /// A task was moved.
    #[args(task, column)]
    Move(u32, u32),
}

/// a nurse's tasks on a board of due, doing and done, each moved along as it goes, with the overdue count on a lamp.
#[component]
pub fn NursingTaskList(props: NursingTaskListProps, cx: Scope<NursingTaskListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let late = move || SharedString::from(copy::NT_OVERDUE().replace("{n}", &props.overdue.get().to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    badge().label(Prop::bind(late)).announce(Prop::bind(late)).variant(Prop::bind(move || if props.overdue.get() > 0 { BadgeVariant::Live } else { BadgeVariant::Outline }))
                )
                .child(
                    kanban().label(copy::NT_LABEL()).columns(split(copy::NT_COLUMNS())).cards(props.tasks).lanes(props.lanes).shift(copy::NT_SHIFT()).empty(copy::NT_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { NursingTaskListVariant::Board => KanbanVariant::Board, NursingTaskListVariant::Lanes => KanbanVariant::Lanes }))
                        .on_move(move |e: &KanbanEvent| if let KanbanEvent::Move(card, col) = e { cx.emit(NursingTaskListEvent::Move(*card, *col)) })
                )
        })
    })
}
