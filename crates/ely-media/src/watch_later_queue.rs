//! 1988 WatchLaterQueue: videos saved for later: the count and a play-all key, then rows that slide aside to pin, share or remove, with an undo. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, HeadingVariant, Size, StackVariant, SwipeActionsVariant, button, heading, stack, swipe_actions};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WatchLaterQueue`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WatchLaterQueueProps {
    /// The saved videos.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each one's channel and length.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Solid or plate keys.
    #[prop(default)]
    pub variant: Prop<WatchLaterQueueVariant>,
}

/// The looks of [`WatchLaterQueue`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WatchLaterQueueVariant {
    /// Solid keys.
    #[default]
    Solid,
    /// Plate keys.
    Plates,
}

/// What a [`WatchLaterQueue`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WatchLaterQueueEvent {
    /// Play all was pressed.
    PlayAll,
    /// A video was pinned.
    #[args(video)]
    Pin(u32),
    /// A video was shared.
    #[args(video)]
    Share(u32),
    /// A video was removed.
    #[args(video)]
    Remove(u32),
}

/// videos saved for later: the count and a play-all key, then rows that slide aside to pin, share or remove, with an undo.
#[component]
pub fn WatchLaterQueue(props: WatchLaterQueueProps, cx: Scope<WatchLaterQueueEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::WL_TITLE()).index(Prop::bind(move || SharedString::from(props.titles.with(|t| t.len()).to_string()))).variant(HeadingVariant::Section)
                        )
                        .child(
                            button().label(copy::WL_PLAY_ALL()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(WatchLaterQueueEvent::PlayAll))
                        )
                )
                .child(
                    swipe_actions().label(copy::WL_TITLE()).titles(props.titles).details(props.details).labels(split(copy::WL_KEYS()))
                        .variant(Prop::bind(move || match props.variant.get() { WatchLaterQueueVariant::Solid => SwipeActionsVariant::Solid, WatchLaterQueueVariant::Plates => SwipeActionsVariant::Plates }))
                        .on_pin(move |i: &u32| cx.emit(WatchLaterQueueEvent::Pin(*i)))
                        .on_export(move |i: &u32| cx.emit(WatchLaterQueueEvent::Share(*i)))
                        .on_delete(move |i: &u32| cx.emit(WatchLaterQueueEvent::Remove(*i)))
                )
        })
    })
}
