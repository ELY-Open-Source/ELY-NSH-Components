//! 1370 LyricsView: a song's words in time: each line in turn, the line being sung marked, and a press on a line to jump there. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, ScrollAreaVariant, Size, StackVariant, button, scroll_area, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LyricsView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LyricsViewProps {
    /// The lines.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Each line's start in seconds.
    #[prop(default)]
    pub times: Prop<Vec<f64>>,
    /// The playhead in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// Rail or native scroll.
    #[prop(default)]
    pub variant: Prop<LyricsViewVariant>,
}

/// The looks of [`LyricsView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LyricsViewVariant {
    /// A rail.
    #[default]
    Rail,
    /// The system's scroll bar.
    Native,
}

/// What a [`LyricsView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LyricsViewEvent {
    /// A line was pressed.
    #[args(seconds)]
    Seek(f64),
}

/// a song's words in time: each line in turn, the line being sung marked, and a press on a line to jump there.
#[component]
pub fn LyricsView(props: LyricsViewProps, cx: Scope<LyricsViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let now = move || { let t = props.at.get(); props.times.with(|ts| ts.iter().rposition(|s| *s <= t).unwrap_or(0)) };
            let lines = dynamic(move || { let k = now(); stack().variant(StackVariant::Column).children(props.lines.get().into_iter().enumerate().map(move |(i, l)| {
                let start = props.times.with(|t| t.get(i).copied().unwrap_or(0.0));
                button().label(l).variant(if i == k { ButtonVariant::Primary } else { ButtonVariant::Quiet }).size(Size::Small).on_press(move || cx.emit(LyricsViewEvent::Seek(start))) })).into_element() });
            scroll_area().label(copy::LY_LABEL()).size(Size::Large)
                .variant(Prop::bind(move || match props.variant.get() { LyricsViewVariant::Rail => ScrollAreaVariant::Rail, LyricsViewVariant::Native => ScrollAreaVariant::Native }))
                .child(
                    lines
                )
        })
    })
}
