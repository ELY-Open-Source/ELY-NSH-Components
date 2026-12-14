//! 0760 DispatchBoard: loads on a board from unassigned to delivered, moved between columns by key, with a status bar counting each column. (compose ad5a89da)

use ely_nsh_base::{KanbanEvent, KanbanVariant, StackVariant, StatusBarVariant, kanban, stack, status_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DispatchBoard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DispatchBoardProps {
    /// The loads.
    #[prop(default)]
    pub loads: Prop<Vec<SharedString>>,
    /// Each load's column: unassigned, assigned, en route, delivered.
    #[prop(default)]
    pub lanes: Prop<Vec<u32>>,
    /// A board or lanes.
    #[prop(default)]
    pub variant: Prop<DispatchBoardVariant>,
}

/// The looks of [`DispatchBoard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DispatchBoardVariant {
    /// A board.
    #[default]
    Board,
    /// Lanes.
    Lanes,
}

/// What a [`DispatchBoard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DispatchBoardEvent {
    /// A load was moved.
    #[args(load, column)]
    Move(u32, u32),
}

/// loads on a board from unassigned to delivered, moved between columns by key, with a status bar counting each column.
#[component]
pub fn DispatchBoard(props: DispatchBoardProps, cx: Scope<DispatchBoardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(Vec::<u32>::new());
            effect(move || at.set(props.lanes.get()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let counts = move || at.with(|a| (0..4u32).map(|c| SharedString::from(a.iter().filter(|&&x| x == c).count().to_string())).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    status_bar().label(copy::DB_COUNTS()).items(split(copy::DB_COLUMNS())).values(Prop::bind(counts)).variant(StatusBarVariant::Bar)
                )
                .child(
                    kanban().label(copy::DB_LABEL()).columns(split(copy::DB_COLUMNS())).cards(props.loads).lanes(Prop::bind(move || at.get())).add(copy::DB_ADD()).shift(copy::DB_SHIFT()).empty(copy::DB_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { DispatchBoardVariant::Board => KanbanVariant::Board, DispatchBoardVariant::Lanes => KanbanVariant::Lanes }))
                        .on_move(move |e: &KanbanEvent| if let KanbanEvent::Move(l, c) = e { at.update(|a| if let Some(x) = a.get_mut(*l as usize) { *x = *c }); cx.emit(DispatchBoardEvent::Move(*l, *c)) })
                )
        })
    })
}
