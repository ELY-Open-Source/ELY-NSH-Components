//! 1480 ProjectStatusBoard: the projects across the stages from shoot to delivered: how many sit in each stage, and the cards to move between columns. (compose dd463052)

use ely_nsh_base::{KanbanEvent, KanbanVariant, KpiStripVariant, StackVariant, kanban, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProjectStatusBoard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProjectStatusBoardProps {
    /// The projects.
    #[prop(default)]
    pub projects: Prop<Vec<SharedString>>,
    /// Each project's stage.
    #[prop(default)]
    pub stages: Prop<Vec<u32>>,
    /// A board or lanes.
    #[prop(default)]
    pub variant: Prop<ProjectStatusBoardVariant>,
}

/// The looks of [`ProjectStatusBoard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProjectStatusBoardVariant {
    /// A board.
    #[default]
    Board,
    /// Lanes.
    Lanes,
}

/// What a [`ProjectStatusBoard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProjectStatusBoardEvent {
    /// A project moved.
    #[args(project, stage)]
    Move(u32, u32),
}

/// the projects across the stages from shoot to delivered: how many sit in each stage, and the cards to move between columns.
#[component]
pub fn ProjectStatusBoard(props: ProjectStatusBoardProps, cx: Scope<ProjectStatusBoardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let counts = move || (0..ely_nsh_base::copy::parts(copy::PB_STAGES()).into_iter().count() as u32).map(|k| SharedString::from(props.stages.with(|st| st.iter().filter(|s| **s == k).count()).to_string())).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::PB_COUNTS()).items(split(copy::PB_STAGES())).values(Prop::bind(counts)).variant(KpiStripVariant::Strip)
                )
                .child(
                    kanban().label(copy::PB_LABEL()).columns(split(copy::PB_STAGES())).cards(props.projects).lanes(props.stages).shift(copy::PB_SHIFT()).empty(copy::PB_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { ProjectStatusBoardVariant::Board => KanbanVariant::Board, ProjectStatusBoardVariant::Lanes => KanbanVariant::Lanes }))
                        .on_move(move |e: &KanbanEvent| if let KanbanEvent::Move(c, l) = e { cx.emit(ProjectStatusBoardEvent::Move(*c, *l)) })
                )
        })
    })
}
