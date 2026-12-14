//! 1276 ClipBlock: a clip on the timeline: its name and bars, a sketch of its level, and keys to duplicate, split or delete it. (compose 39f40aa2)

use ely_nsh_base::{CardVariant, Size, SparklineVariant, button_group, card, sparkline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ClipBlock`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ClipBlockProps {
    /// The clip name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The first bar, from 1.
    #[prop(default)]
    pub start: Prop<u32>,
    /// The length in bars.
    #[prop(default)]
    pub length: Prop<u32>,
    /// The level sketch, 0 to 1.
    #[prop(default)]
    pub levels: Prop<Vec<f64>>,
    /// Outline or ink card.
    #[prop(default)]
    pub variant: Prop<ClipBlockVariant>,
}

/// The looks of [`ClipBlock`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ClipBlockVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// An ink card.
    Ink,
}

/// What a [`ClipBlock`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClipBlockEvent {
    /// A key was pressed: 0 duplicate, 1 split, 2 delete.
    #[args(action)]
    Act(u32),
}

/// a clip on the timeline: its name and bars, a sketch of its level, and keys to duplicate, split or delete it.
#[component]
pub fn ClipBlock(props: ClipBlockProps, cx: Scope<ClipBlockEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let bars = move || SharedString::from(copy::CB_BARS().replace("{start}", &props.start.get().to_string()).replace("{end}", &(props.start.get() + props.length.get().max(1) - 1).to_string()));
            card().title(props.name).meta(Prop::bind(bars)).variant(Prop::bind(move || match props.variant.get() { ClipBlockVariant::Outline => CardVariant::Outline, ClipBlockVariant::Ink => CardVariant::Ink }))
                .child(
                    sparkline().label(copy::CB_LEVEL()).values(props.levels).variant(SparklineVariant::Bars).size(Size::Small)
                )
                .child(
                    button_group().label(copy::CB_ACTIONS()).items(split(copy::CB_KEYS())).size(Size::Small).on_press(move |i: &u32| cx.emit(ClipBlockEvent::Act(*i)))
                )
        })
    })
}
