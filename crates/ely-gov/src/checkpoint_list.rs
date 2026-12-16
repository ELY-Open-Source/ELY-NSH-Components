//! 2498 CheckpointList: the road checkpoints: open, closed or all, and each checkpoint as a card with its road and vehicles checked today. (compose 5fb7f096)

use ely_nsh_base::{CardGridVariant, Size, StackVariant, card_grid, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CheckpointList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CheckpointListProps {
    /// The checkpoints.
    #[prop(default)]
    pub checkpoints: Prop<Vec<SharedString>>,
    /// Each checkpoint's road.
    #[prop(default)]
    pub roads: Prop<Vec<SharedString>>,
    /// The checkpoints open.
    #[prop(default)]
    pub open: Prop<Vec<u32>>,
    /// Vehicles checked today at each.
    #[prop(default)]
    pub checked: Prop<Vec<u32>>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<CheckpointListVariant>,
}

/// The looks of [`CheckpointList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CheckpointListVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`CheckpointList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckpointListEvent {
    /// A checkpoint was opened.
    #[args(checkpoint)]
    Open(u32),
}

/// the road checkpoints: open, closed or all, and each checkpoint as a card with its road and vehicles checked today.
#[component]
pub fn CheckpointList(props: CheckpointListProps, cx: Scope<CheckpointListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let show = signal(0u32);
            let is_open = move |i: usize| props.open.with(|o| o.contains(&(i as u32)));
            let shown = move || props.checkpoints.with(|c| (0..c.len()).filter(|i| match show.get() { 1 => is_open(*i), 2 => !is_open(*i), _ => true }).collect::<Vec<_>>());
            let cell = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            let meta = move || shown().into_iter().map(|i| SharedString::from(copy::KP_META().replace("{road}", &props.roads.with(|r| cell(r, i))).replace("{n}", &props.checked.with(|c| c.get(i).copied().unwrap_or(0)).to_string()))).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::KP_SHOW()).items(split(copy::KP_FILTERS())).value(Prop::bind(move || show.get())).size(Size::Small).on_change(move |i: &u32| show.set(*i))
                )
                .child(
                    card_grid().label(copy::KP_TITLE()).titles(Prop::bind(move || shown().into_iter().map(|i| props.checkpoints.with(|c| cell(c, i))).collect::<Vec<_>>())).meta(Prop::bind(meta))
                        .variant(Prop::bind(move || match props.variant.get() { CheckpointListVariant::Grid => CardGridVariant::Grid, CheckpointListVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| if let Some(n) = shown().get(*i as usize) { cx.emit(CheckpointListEvent::Open(*n as u32)) })
                )
        })
    })
}
