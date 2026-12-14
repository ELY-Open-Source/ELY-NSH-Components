//! 2055 AssignmentDesk: the day's story ideas on a board: pitched, assigned, filing and filed columns, each card stepping along, and a key to pitch a new one. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, HeadingVariant, KanbanEvent, KanbanVariant, Size, StackVariant, button, heading, kanban, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AssignmentDesk`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AssignmentDeskProps {
    /// The ideas.
    #[prop(default)]
    pub stories: Prop<Vec<SharedString>>,
    /// Each one's column.
    #[prop(default)]
    pub stages: Prop<Vec<u32>>,
    /// A board or lanes.
    #[prop(default)]
    pub variant: Prop<AssignmentDeskVariant>,
}

/// The looks of [`AssignmentDesk`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AssignmentDeskVariant {
    /// A board.
    #[default]
    Board,
    /// Lanes.
    Lanes,
}

/// What a [`AssignmentDesk`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AssignmentDeskEvent {
    /// An idea moved.
    #[args(story, column)]
    Move(u32, u32),
    /// A new idea was asked for.
    Pitch,
}

/// the day's story ideas on a board: pitched, assigned, filing and filed columns, each card stepping along, and a key to pitch a new one.
#[component]
pub fn AssignmentDesk(props: AssignmentDeskProps, cx: Scope<AssignmentDeskEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::AJ_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            button().label(copy::AJ_PITCH()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(AssignmentDeskEvent::Pitch))
                        )
                )
                .child(
                    kanban().label(copy::AJ_LABEL()).columns(split(copy::AJ_COLUMNS())).cards(props.stories).lanes(props.stages).add("").shift(copy::AJ_SHIFT()).empty(copy::AJ_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { AssignmentDeskVariant::Board => KanbanVariant::Board, AssignmentDeskVariant::Lanes => KanbanVariant::Lanes }))
                        .on_move(move |e: &KanbanEvent| if let KanbanEvent::Move(c, l) = e { cx.emit(AssignmentDeskEvent::Move(*c, *l)) })
                )
        })
    })
}
