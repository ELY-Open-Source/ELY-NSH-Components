//! 1371 QueueList: what plays next: the queue with each track's length, the track playing marked, how many are left, and a key to clear the queue. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, HeadingVariant, PlaylistVariant, Size, StackVariant, button, heading, playlist, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QueueList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QueueListProps {
    /// The tracks in order.
    #[prop(default)]
    pub tracks: Prop<Vec<SharedString>>,
    /// Each track's length as m:ss.
    #[prop(default)]
    pub durations: Prop<Vec<SharedString>>,
    /// The track playing.
    #[prop(default)]
    pub current: Prop<u32>,
    /// It plays.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// Ruled or block rows.
    #[prop(default)]
    pub variant: Prop<QueueListVariant>,
}

/// The looks of [`QueueList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QueueListVariant {
    /// Ruled rows.
    #[default]
    Ruled,
    /// Block rows.
    Blocks,
}

/// What a [`QueueList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QueueListEvent {
    /// A track was chosen.
    #[args(track)]
    Select(u32),
    /// Clear was pressed.
    Clear,
}

/// what plays next: the queue with each track's length, the track playing marked, how many are left, and a key to clear the queue.
#[component]
pub fn QueueList(props: QueueListProps, cx: Scope<QueueListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let left = move || SharedString::from(copy::QL_LEFT().replace("{n}", &props.tracks.with(|t| t.len()).saturating_sub(props.current.get() as usize + 1).to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::QL_TITLE()).index(Prop::bind(left)).variant(HeadingVariant::Section)
                        )
                        .child(
                            button().label(copy::QL_CLEAR()).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(QueueListEvent::Clear))
                        )
                )
                .child(
                    playlist().label(copy::QL_LIST()).tracks(props.tracks).durations(props.durations).value(props.current).playing(props.playing).count(copy::QL_COUNT()).current_label(copy::QL_NOW())
                        .variant(Prop::bind(move || match props.variant.get() { QueueListVariant::Ruled => PlaylistVariant::Ruled, QueueListVariant::Blocks => PlaylistVariant::Blocks }))
                        .on_select(move |i: &u32| cx.emit(QueueListEvent::Select(*i)))
                )
        })
    })
}
