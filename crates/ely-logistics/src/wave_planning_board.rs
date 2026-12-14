//! 0729 WavePlanningBoard: picking waves planned on a bar chart of start and length, their orders on a board across the waves, the next wave released with a held key. (compose ad5a89da)

use ely_nsh_base::{GanttChartVariant, HoldButtonVariant, KanbanEvent, KanbanVariant, StackVariant, gantt_chart, hold_button, kanban, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WavePlanningBoard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WavePlanningBoardProps {
    /// The waves.
    #[prop(default)]
    pub waves: Prop<Vec<SharedString>>,
    /// Each wave's first hour, from 1.
    #[prop(default)]
    pub starts: Prop<Vec<u32>>,
    /// How many hours each runs.
    #[prop(default)]
    pub hours: Prop<Vec<u32>>,
    /// The orders to place.
    #[prop(default)]
    pub orders: Prop<Vec<SharedString>>,
    /// Each order's wave.
    #[prop(default)]
    pub lanes: Prop<Vec<u32>>,
    /// A board or lanes.
    #[prop(default)]
    pub variant: Prop<WavePlanningBoardVariant>,
}

/// The looks of [`WavePlanningBoard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WavePlanningBoardVariant {
    /// A board.
    #[default]
    Board,
    /// Lanes.
    Lanes,
}

/// What a [`WavePlanningBoard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WavePlanningBoardEvent {
    /// An order was moved.
    #[args(order, wave)]
    Move(u32, u32),
    /// The next wave was released.
    Release,
}

/// picking waves planned on a bar chart of start and length, their orders on a board across the waves, the next wave released with a held key.
#[component]
pub fn WavePlanningBoard(props: WavePlanningBoardProps, cx: Scope<WavePlanningBoardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    gantt_chart().label(copy::WV_PLAN()).tasks(props.waves).starts(props.starts).durations(props.hours).today(1).marks(split(copy::WV_MARKS())).bar(copy::WV_BAR()).variant(GanttChartVariant::Ruled)
                )
                .child(
                    kanban().label(copy::WV_BOARD()).columns(props.waves).cards(props.orders).lanes(props.lanes).add("").shift(copy::WV_SHIFT()).empty(copy::WV_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { WavePlanningBoardVariant::Board => KanbanVariant::Board, WavePlanningBoardVariant::Lanes => KanbanVariant::Lanes }))
                        .on_move(move |e: &KanbanEvent| if let KanbanEvent::Move(o, w) = e { cx.emit(WavePlanningBoardEvent::Move(*o, *w)) })
                )
                .child(
                    hold_button().label(copy::WV_RELEASE()).variant(HoldButtonVariant::Confirm).on_confirm(move || cx.emit(WavePlanningBoardEvent::Release))
                )
        })
    })
}
