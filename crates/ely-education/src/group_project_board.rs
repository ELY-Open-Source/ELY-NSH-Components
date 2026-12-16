//! 0966 GroupProjectBoard: a group's project tasks: the team, how much is done, and the tasks in to do, doing and done columns that move as work goes on, with a key under each column to add one. (compose 06b0671c)

use ely_nsh_base::{AvatarGroupVariant, HeadingVariant, KanbanEvent, KanbanVariant, ProgressBarVariant, Size, StackVariant, avatar_group, heading, kanban, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GroupProjectBoard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GroupProjectBoardProps {
    /// The project.
    #[prop(default)]
    pub project: Prop<SharedString>,
    /// The team.
    #[prop(default)]
    pub members: Prop<Vec<SharedString>>,
    /// The tasks.
    #[prop(default)]
    pub tasks: Prop<Vec<SharedString>>,
    /// Each task's column: to do, doing, done.
    #[prop(default)]
    pub lanes: Prop<Vec<u32>>,
    /// Board or lanes.
    #[prop(default)]
    pub variant: Prop<GroupProjectBoardVariant>,
}

/// The looks of [`GroupProjectBoard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GroupProjectBoardVariant {
    /// A board.
    #[default]
    Board,
    /// Lanes.
    Lanes,
}

/// What a [`GroupProjectBoard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GroupProjectBoardEvent {
    /// A task was moved.
    #[args(task, column)]
    Move(u32, u32),
    /// A new task was asked for.
    #[args(column)]
    Add(u32),
}

/// a group's project tasks: the team, how much is done, and the tasks in to do, doing and done columns that move as work goes on, with a key under each column to add one.
#[component]
pub fn GroupProjectBoard(props: GroupProjectBoardProps, cx: Scope<GroupProjectBoardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let lanes = signal(Vec::<u32>::new());
            effect(move || lanes.set(props.lanes.get()));
            let share = move || lanes.with(|l| if l.is_empty() { 0.0 } else { l.iter().filter(|x| **x == 2).count() as f64 / l.len() as f64 * 100.0 });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.project).variant(HeadingVariant::Section)
                        )
                        .child(
                            avatar_group().names(props.members).label(copy::GP_TEAM()).max(5).overflow(copy::GP_OVERFLOW()).more(copy::GP_MORE()).variant(AvatarGroupVariant::Stack).size(Size::Small)
                        )
                )
                .child(
                    progress_bar().label(copy::GP_DONE()).value(Prop::bind(share)).format(copy::GP_FORMAT()).variant(ProgressBarVariant::Cells)
                )
                .child(
                    kanban().label(copy::GP_LABEL()).columns(split(copy::GP_COLUMNS())).cards(props.tasks).lanes(props.lanes).add(copy::GP_ADD()).shift(copy::GP_SHIFT()).empty(copy::GP_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { GroupProjectBoardVariant::Board => KanbanVariant::Board, GroupProjectBoardVariant::Lanes => KanbanVariant::Lanes }))
                        .on_move(move |e: &KanbanEvent| { if let KanbanEvent::Move(t, c) = e { lanes.update(|l| { if let Some(x) = l.get_mut(*t as usize) { *x = *c } }); cx.emit(GroupProjectBoardEvent::Move(*t, *c)) } })
                        .on_add(move |c: &u32| cx.emit(GroupProjectBoardEvent::Add(*c)))
                )
        })
    })
}
