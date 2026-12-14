//! 1987 ContinueWatching: videos started but not finished: a strip of frames, each with a bar of how much is watched and the time left, and a key to drop it. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, HeadingVariant, ProgressBarVariant, ScrollAreaVariant, Size, StackVariant, ThumbnailVariant, button, heading, progress_bar, scroll_area, stack, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ContinueWatching`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ContinueWatchingProps {
    /// Each video's frame.
    #[prop(default)]
    pub srcs: Prop<Vec<SharedString>>,
    /// The videos.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// How much of each is watched, 0 to 1.
    #[prop(default)]
    pub watched: Prop<Vec<f64>>,
    /// The time left in each.
    #[prop(default)]
    pub left: Prop<Vec<SharedString>>,
    /// Framed or film frames.
    #[prop(default)]
    pub variant: Prop<ContinueWatchingVariant>,
}

/// The looks of [`ContinueWatching`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ContinueWatchingVariant {
    /// Frames.
    #[default]
    Frame,
    /// Film frames.
    Film,
}

/// What a [`ContinueWatching`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContinueWatchingEvent {
    /// A video was resumed.
    #[args(video)]
    Resume(u32),
    /// A video was dropped.
    #[args(video)]
    Remove(u32),
}

/// videos started but not finished: a strip of frames, each with a bar of how much is watched and the time left, and a key to drop it.
#[component]
pub fn ContinueWatching(props: ContinueWatchingProps, cx: Scope<ContinueWatchingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let gone = signal(Vec::<usize>::new());
            let strip = dynamic(move || { let look = match props.variant.get() { ContinueWatchingVariant::Frame => ThumbnailVariant::Frame, ContinueWatchingVariant::Film => ThumbnailVariant::Film }; let out = gone.get();
              stack().variant(StackVariant::Row).children(props.titles.get().into_iter().enumerate().filter(move |(i, _)| !out.contains(i)).map(move |(i, t)|
                stack().variant(StackVariant::Column)
                  .child(thumbnail().src(props.srcs.with(|s| s.get(i).cloned().unwrap_or_default())).label(t.clone()).duration(props.left.with(|l| l.get(i).cloned().unwrap_or_default())).announce(copy::CW_ANNOUNCE()).variant(look).on_press(move || cx.emit(ContinueWatchingEvent::Resume(i as u32))))
                  .child(progress_bar().label(t).format("").value(props.watched.with(|w| w.get(i).copied().unwrap_or(0.0)) * 100.0).variant(ProgressBarVariant::Fill).size(Size::Small))
                  .child(button().label(copy::CW_REMOVE()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || { gone.update(|g| g.push(i)); cx.emit(ContinueWatchingEvent::Remove(i as u32)) })))).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::CW_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    scroll_area().label(copy::CW_TITLE()).variant(ScrollAreaVariant::Rail)
                        .child(
                            strip
                        )
                )
        })
    })
}
