//! 0372 TopMoversList: the day's gainers, losers or most active as a ranked list, the board picked on a segmented switch. (compose b5d59089)

use ely_nsh_base::{ListVariant, Size, StackVariant, list, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TopMoversList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TopMoversListProps {
    /// Per board (gainers, losers, active), `symbol|detail` per row.
    #[prop(default)]
    pub boards: Prop<Vec<Vec<SharedString>>>,
    /// The board shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Ranked rows or plain rows.
    #[prop(default)]
    pub variant: Prop<TopMoversListVariant>,
    /// The row height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`TopMoversList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TopMoversListVariant {
    /// Numbered rows.
    #[default]
    Index,
    /// Plain rows.
    Rows,
}

/// What a [`TopMoversList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TopMoversListEvent {
    /// A row of the shown board was opened.
    #[args(index)]
    Select(u32),
}

/// the day's gainers, losers or most active as a ranked list, the board picked on a segmented switch.
#[component]
pub fn TopMoversList(props: TopMoversListProps, cx: Scope<TopMoversListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let board = signal(0u32);
            effect(move || board.set(props.value.get()));
            let boards: Vec<SharedString> = [copy::TM_GAINERS(), copy::TM_LOSERS(), copy::TM_ACTIVE()].map(SharedString::from).to_vec();
            let part = move |k: usize| props.boards.with(|b| b.get(board.get() as usize).map(|rows| rows.iter().map(|r| SharedString::from(r.split('|').nth(k).unwrap_or_default().to_owned())).collect::<Vec<_>>()).unwrap_or_default());
            stack().variant(StackVariant::Column).size(props.size)
                .child(
                    segmented_control().label(copy::TM_BOARD()).items(boards).value(Prop::bind(move || board.get())).size(props.size)
                        .on_change(move |i: &u32| board.set(*i))
                )
                .child(
                    list().label(copy::TM_TITLE()).items(Prop::bind(move || part(0))).descriptions(Prop::bind(move || part(1))).empty(copy::TM_EMPTY()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { TopMoversListVariant::Index => ListVariant::Index, TopMoversListVariant::Rows => ListVariant::Rows }))
                        .on_select(move |i: &u32| cx.emit(TopMoversListEvent::Select(*i)))
                )
        })
    })
}
