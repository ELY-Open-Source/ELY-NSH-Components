//! 0691 OrderFulfillmentQueue: orders waiting to go out as cards on a board, picked, packed and shipped, moved along a column at a time. (compose bb3b4726)

use ely_nsh_base::{KanbanEvent, KanbanVariant, kanban};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OrderFulfillmentQueue`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OrderFulfillmentQueueProps {
    /// Each order card.
    #[prop(default)]
    pub orders: Prop<Vec<SharedString>>,
    /// Each order's column: 0 to pick, 1 packed, 2 shipped.
    #[prop(default)]
    pub stages: Prop<Vec<u32>>,
    /// A board or lanes.
    #[prop(default)]
    pub variant: Prop<OrderFulfillmentQueueVariant>,
}

/// The looks of [`OrderFulfillmentQueue`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OrderFulfillmentQueueVariant {
    /// A board.
    #[default]
    Board,
    /// Lanes.
    Lanes,
}

/// What a [`OrderFulfillmentQueue`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OrderFulfillmentQueueEvent {
    /// An order was moved.
    #[args(order, column)]
    Move(u32, u32),
}

/// orders waiting to go out as cards on a board, picked, packed and shipped, moved along a column at a time.
#[component]
pub fn OrderFulfillmentQueue(props: OrderFulfillmentQueueProps, cx: Scope<OrderFulfillmentQueueEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            kanban().label(copy::FQ_LABEL()).columns(split(copy::FQ_COLUMNS())).cards(props.orders).lanes(props.stages).add("").shift(copy::FQ_SHIFT()).empty(copy::FQ_EMPTY())
                .variant(Prop::bind(move || match props.variant.get() { OrderFulfillmentQueueVariant::Board => KanbanVariant::Board, OrderFulfillmentQueueVariant::Lanes => KanbanVariant::Lanes }))
                .on_move(move |e: &KanbanEvent| if let KanbanEvent::Move(card, col) = e { cx.emit(OrderFulfillmentQueueEvent::Move(*card, *col)) })
        })
    })
}
