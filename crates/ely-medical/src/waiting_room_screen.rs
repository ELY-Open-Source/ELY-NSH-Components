//! 0847 WaitingRoomScreen: the screen in a waiting room: the numbers just called scrolling on a dot display with their rooms, and the queue as a table of number, room and state. (compose 7c58d73b)

use ely_nsh_base::{DataTableVariant, DotMatrixDisplayVariant, Size, StackVariant, data_table, dot_matrix_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WaitingRoomScreen`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WaitingRoomScreenProps {
    /// The latest calls, as `A12 ROOM 3`.
    #[prop(default)]
    pub calls: Prop<Vec<SharedString>>,
    /// Each in the queue: number, room, state.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Ink or paper display.
    #[prop(default)]
    pub variant: Prop<WaitingRoomScreenVariant>,
    /// The dot pitch.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`WaitingRoomScreen`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WaitingRoomScreenVariant {
    /// An ink display.
    #[default]
    Ink,
    /// A paper display.
    Paper,
}

/// the screen in a waiting room: the numbers just called scrolling on a dot display with their rooms, and the queue as a table of number, room and state.
#[component]
pub fn WaitingRoomScreen(props: WaitingRoomScreenProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    dot_matrix_display().label(copy::WR_CALLED()).messages(props.calls).value(0).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { WaitingRoomScreenVariant::Ink => DotMatrixDisplayVariant::Ink, WaitingRoomScreenVariant::Paper => DotMatrixDisplayVariant::Paper }))
                )
                .child(
                    data_table().label(copy::WR_QUEUE()).columns(split(copy::WR_COLUMNS())).rows(props.rows).empty(copy::WR_EMPTY()).variant(DataTableVariant::Ledger).size(Size::Large)
                )
        })
    })
}
