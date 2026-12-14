//! 0955 BreakoutRooms: splitting the class into rooms: each room a column with its students as cards that can be moved between rooms, the time the rooms run for, and keys to shuffle and open them. (compose 0ca0a536)

use ely_nsh_base::{ButtonVariant, KanbanEvent, KanbanVariant, NumberFieldVariant, NumberRange, Size, StackVariant, button, kanban, number_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BreakoutRooms`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BreakoutRoomsProps {
    /// The room names.
    #[prop(default)]
    pub rooms: Prop<Vec<SharedString>>,
    /// The students.
    #[prop(default)]
    pub students: Prop<Vec<SharedString>>,
    /// Each student's room.
    #[prop(default)]
    pub lanes: Prop<Vec<u32>>,
    /// How long the rooms run.
    #[prop(default)]
    pub minutes: Prop<f64>,
    /// Board or lanes.
    #[prop(default)]
    pub variant: Prop<BreakoutRoomsVariant>,
}

/// The looks of [`BreakoutRooms`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BreakoutRoomsVariant {
    /// A board.
    #[default]
    Board,
    /// Lanes.
    Lanes,
}

/// What a [`BreakoutRooms`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BreakoutRoomsEvent {
    /// A student was moved.
    #[args(student, room)]
    Move(u32, u32),
    /// Shuffling was asked for.
    Shuffle,
    /// The rooms were opened.
    #[args(minutes)]
    Open(f64),
}

/// splitting the class into rooms: each room a column with its students as cards that can be moved between rooms, the time the rooms run for, and keys to shuffle and open them.
#[component]
pub fn BreakoutRooms(props: BreakoutRoomsProps, cx: Scope<BreakoutRoomsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let minutes = signal(10.0f64);
            effect(move || minutes.set(props.minutes.get()));
            stack().variant(StackVariant::Column)
                .child(
                    kanban().label(copy::BR_LABEL()).columns(props.rooms).cards(props.students).lanes(props.lanes).add("").shift(copy::BR_SHIFT()).empty(copy::BR_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { BreakoutRoomsVariant::Board => KanbanVariant::Board, BreakoutRoomsVariant::Lanes => KanbanVariant::Lanes }))
                        .on_move(move |e: &KanbanEvent| { if let KanbanEvent::Move(s, r) = e { cx.emit(BreakoutRoomsEvent::Move(*s, *r)) } })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_field().label(copy::BR_MINUTES()).value(Prop::bind(move || minutes.get())).range(NumberRange::new(1.0, 60.0, 1.0)).units(vec![SharedString::from(copy::BR_UNIT())]).variant(NumberFieldVariant::Stepper).size(Size::Small)
                                .on_change(move |v: &f64| minutes.set(*v))
                        )
                        .child(
                            button().label(copy::BR_SHUFFLE()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(BreakoutRoomsEvent::Shuffle))
                        )
                        .child(
                            button().label(copy::BR_OPEN()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(BreakoutRoomsEvent::Open(minutes.get())))
                        )
                )
        })
    })
}
