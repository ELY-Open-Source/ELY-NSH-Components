//! 2224 WorkOrderBoard: work orders on a board: released, running, held and done as columns, each order a card to move along. (compose 0b56c0d9)

use ely_nsh_base::{HeadingVariant, KanbanEvent, KanbanVariant, StackVariant, heading, kanban, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WorkOrderBoard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WorkOrderBoardProps {
    /// Each work order.
    #[prop(default)]
    pub cards: Prop<Vec<SharedString>>,
    /// Each order's column.
    #[prop(default)]
    pub lanes: Prop<Vec<u32>>,
    /// A board or lanes.
    #[prop(default)]
    pub variant: Prop<WorkOrderBoardVariant>,
}

/// The looks of [`WorkOrderBoard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WorkOrderBoardVariant {
    /// A board.
    #[default]
    Board,
    /// Lanes.
    Lanes,
}

/// What a [`WorkOrderBoard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WorkOrderBoardEvent {
    /// An order moved to a column.
    #[args(order, column)]
    Move(u32, u32),
}

/// work orders on a board: released, running, held and done as columns, each order a card to move along.
#[component]
pub fn WorkOrderBoard(props: WorkOrderBoardProps, cx: Scope<WorkOrderBoardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::WB_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    kanban().label(copy::WB_TITLE()).columns(split(copy::WB_COLUMNS())).cards(props.cards).lanes(props.lanes).add(copy::WB_ADD()).shift(copy::WB_SHIFT()).empty(copy::WB_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { WorkOrderBoardVariant::Board => KanbanVariant::Board, WorkOrderBoardVariant::Lanes => KanbanVariant::Lanes }))
                        .on_move(move |e: &KanbanEvent| if let KanbanEvent::Move(c, l) = e { cx.emit(WorkOrderBoardEvent::Move(*c, *l)) })
                )
        })
    })
}
