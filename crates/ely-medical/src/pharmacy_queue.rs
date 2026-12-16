//! 0903 PharmacyQueue: prescriptions moving through a pharmacy: received, filling, checking and ready as columns, each moved along, with how many wait and the average wait on a strip. (compose 7c58d73b)

use ely_nsh_base::{KanbanEvent, KanbanVariant, KpiStripVariant, StackVariant, kanban, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PharmacyQueue`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PharmacyQueueProps {
    /// The prescriptions: number and patient.
    #[prop(default)]
    pub orders: Prop<Vec<SharedString>>,
    /// Each one's column.
    #[prop(default)]
    pub lanes: Prop<Vec<u32>>,
    /// The average wait.
    #[prop(default)]
    pub wait: Prop<SharedString>,
    /// A board or lanes.
    #[prop(default)]
    pub variant: Prop<PharmacyQueueVariant>,
}

/// The looks of [`PharmacyQueue`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PharmacyQueueVariant {
    /// A board.
    #[default]
    Board,
    /// Lanes.
    Lanes,
}

/// What a [`PharmacyQueue`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PharmacyQueueEvent {
    /// An order was moved.
    #[args(order, column)]
    Move(u32, u32),
}

/// prescriptions moving through a pharmacy: received, filling, checking and ready as columns, each moved along, with how many wait and the average wait on a strip.
#[component]
pub fn PharmacyQueue(props: PharmacyQueueProps, cx: Scope<PharmacyQueueEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::QU_STATS()).items(split(copy::QU_STAT_NAMES())).variant(KpiStripVariant::Ink)
                        .values(Prop::bind(move || vec![SharedString::from(props.lanes.with(|l| l.iter().filter(|x| **x < 3).count()).to_string()), props.wait.get()]))
                )
                .child(
                    kanban().label(copy::QU_LABEL()).columns(split(copy::QU_COLUMNS())).cards(props.orders).lanes(props.lanes).shift(copy::QU_SHIFT()).empty(copy::QU_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { PharmacyQueueVariant::Board => KanbanVariant::Board, PharmacyQueueVariant::Lanes => KanbanVariant::Lanes }))
                        .on_move(move |e: &KanbanEvent| if let KanbanEvent::Move(card, col) = e { cx.emit(PharmacyQueueEvent::Move(*card, *col)) })
                )
        })
    })
}
