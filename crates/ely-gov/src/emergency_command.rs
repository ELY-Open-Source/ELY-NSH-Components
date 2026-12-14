//! 2451 EmergencyCommand: the emergency command board: the incident and its response level, the headline figures, and the response tasks moved across a board. (compose 13cd6e1b)

use ely_nsh_base::{KanbanEvent, KanbanVariant, KpiStripVariant, PanelVariant, kanban, kpi_strip, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EmergencyCommand`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EmergencyCommandProps {
    /// The incident.
    #[prop(default)]
    pub incident: Prop<SharedString>,
    /// The response level: 0 level IV up to 3 level I.
    #[prop(default)]
    pub level: Prop<u32>,
    /// Units out, people moved, injured, shelters open.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// The response tasks.
    #[prop(default)]
    pub tasks: Prop<Vec<SharedString>>,
    /// Each task's column.
    #[prop(default)]
    pub lanes: Prop<Vec<u32>>,
    /// A board or lanes.
    #[prop(default)]
    pub variant: Prop<EmergencyCommandVariant>,
}

/// The looks of [`EmergencyCommand`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EmergencyCommandVariant {
    /// A board.
    #[default]
    Board,
    /// Lanes.
    Lanes,
}

/// What a [`EmergencyCommand`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EmergencyCommandEvent {
    /// A task was moved.
    #[args(task, column)]
    Move(u32, u32),
}

/// the emergency command board: the incident and its response level, the headline figures, and the response tasks moved across a board.
#[component]
pub fn EmergencyCommand(props: EmergencyCommandProps, cx: Scope<EmergencyCommandEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let nth = |s: SharedString, i: u32| ely_nsh_base::copy::part(s, i as usize);
            panel().title(props.incident).meta(Prop::bind(move || nth(copy::EM_LEVELS(), props.level.get()))).variant(PanelVariant::Ink)
                .child(
                    kpi_strip().label(copy::EM_FIGURES()).items(split(copy::EM_TERMS())).values(props.figures).variant(KpiStripVariant::Ink)
                )
                .child(
                    kanban().label(copy::EM_TASKS()).columns(split(copy::EM_COLUMNS())).cards(props.tasks).lanes(props.lanes).shift(copy::EM_SHIFT()).empty(copy::EM_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { EmergencyCommandVariant::Board => KanbanVariant::Board, EmergencyCommandVariant::Lanes => KanbanVariant::Lanes }))
                        .on_move(move |e: &KanbanEvent| if let KanbanEvent::Move(t, c) = e { cx.emit(EmergencyCommandEvent::Move(*t, *c)) })
                )
        })
    })
}
