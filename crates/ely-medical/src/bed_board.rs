//! 0863 BedBoard: a ward's beds at a glance: how many are taken, free or being cleaned, and each bed as a tile with its patient and state. (compose 3d84b62d)

use ely_nsh_base::{CardGridVariant, KpiStripVariant, StackVariant, card_grid, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BedBoard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BedBoardProps {
    /// The bed codes.
    #[prop(default)]
    pub beds: Prop<Vec<SharedString>>,
    /// Who is in each; empty for none.
    #[prop(default)]
    pub patients: Prop<Vec<SharedString>>,
    /// Each bed's state: 0 taken, 1 free, 2 cleaning, 3 blocked.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<BedBoardVariant>,
}

/// The looks of [`BedBoard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BedBoardVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`BedBoard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BedBoardEvent {
    /// A bed was opened.
    #[args(bed)]
    Open(u32),
}

/// a ward's beds at a glance: how many are taken, free or being cleaned, and each bed as a tile with its patient and state.
#[component]
pub fn BedBoard(props: BedBoardProps, cx: Scope<BedBoardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let count = move |k: u32| props.states.with(|s| s.iter().filter(|x| **x == k).count()).to_string();
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::BB_COUNTS()).items(split(copy::BB_STATES())).values(Prop::bind(move || (0..4).map(|k| SharedString::from(count(k))).collect::<Vec<_>>())).variant(KpiStripVariant::Ink)
                )
                .child(
                    card_grid().label(copy::BB_LABEL()).titles(props.beds)
                        .meta(Prop::bind(move || { let words = split(copy::BB_STATES()); props.states.with(|s| props.patients.with(|p| s.iter().enumerate().map(|(i, k)| { let who = p.get(i).cloned().unwrap_or_default(); SharedString::from(if who.is_empty() { words[(*k).min(3) as usize].to_string() } else { format!("{} · {}", words[(*k).min(3) as usize], who) }) }).collect::<Vec<_>>())) }))
                        .variant(Prop::bind(move || match props.variant.get() { BedBoardVariant::Grid => CardGridVariant::Grid, BedBoardVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| cx.emit(BedBoardEvent::Open(*i)))
                )
        })
    })
}
