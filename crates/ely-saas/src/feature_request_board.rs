//! 1158 FeatureRequestBoard: what customers ask the product to do: requests on a board from review to shipped, each with its votes, sorted by votes or age, and a box to post a new one. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, KanbanEvent, KanbanVariant, Size, StackVariant, button, kanban, segmented_control, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FeatureRequestBoard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FeatureRequestBoardProps {
    /// The requests.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each request's votes.
    #[prop(default)]
    pub votes: Prop<Vec<u32>>,
    /// Each request's stage: 0 review, 1 planned, 2 building, 3 shipped.
    #[prop(default)]
    pub lanes: Prop<Vec<u32>>,
    /// A board or lanes.
    #[prop(default)]
    pub variant: Prop<FeatureRequestBoardVariant>,
}

/// The looks of [`FeatureRequestBoard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FeatureRequestBoardVariant {
    /// A board.
    #[default]
    Board,
    /// Lanes.
    Lanes,
}

/// What a [`FeatureRequestBoard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FeatureRequestBoardEvent {
    /// A request was posted.
    #[args(title)]
    Post(String),
    /// A request moved.
    #[args(request, stage)]
    Move(u32, u32),
}

/// what customers ask the product to do: requests on a board from review to shipped, each with its votes, sorted by votes or age, and a box to post a new one.
#[component]
pub fn FeatureRequestBoard(props: FeatureRequestBoardProps, cx: Scope<FeatureRequestBoardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let sort = signal(0u32);
            let draft = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let order = move || { let mut o: Vec<usize> = (0..props.titles.with(|t| t.len())).collect(); if sort.get() == 0 { props.votes.with(|v| o.sort_by_key(|i| std::cmp::Reverse(v.get(*i).copied().unwrap_or(0)))) } else { o.reverse() } o };
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::FR_SORT()).items(split(copy::FR_SORTS())).value(Prop::bind(move || sort.get())).size(Size::Small).on_change(move |i: &u32| sort.set(*i))
                )
                .child(
                    kanban().label(copy::FR_LABEL()).columns(split(copy::FR_STAGES())).shift(copy::FR_SHIFT()).empty(copy::FR_EMPTY())
                        .cards(Prop::bind(move || props.titles.with(|t| props.votes.with(|v| order().into_iter().map(|i| SharedString::from(copy::FR_CARD().replace("{title}", &t[i]).replace("{n}", &v.get(i).copied().unwrap_or(0).to_string()))).collect::<Vec<_>>()))))
                        .lanes(Prop::bind(move || props.lanes.with(|l| order().into_iter().map(|i| l.get(i).copied().unwrap_or(0)).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { FeatureRequestBoardVariant::Board => KanbanVariant::Board, FeatureRequestBoardVariant::Lanes => KanbanVariant::Lanes }))
                        .on_move(move |e: &KanbanEvent| { if let KanbanEvent::Move(c, l) = e { if let Some(at) = order().get(*c as usize) { cx.emit(FeatureRequestBoardEvent::Move(*at as u32, *l)) } } })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text_field().label(copy::FR_NEW()).placeholder(copy::FR_NEW_HINT()).value(Prop::bind(move || SharedString::from(draft.get()))).size(Size::Small).on_change(move |v: &String| draft.set(v.clone()))
                        )
                        .child(
                            button().label(copy::FR_POST()).variant(ButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || draft.get().trim().is_empty())).on_press(move || { cx.emit(FeatureRequestBoardEvent::Post(draft.get())); draft.set(String::new()) })
                        )
                )
        })
    })
}
