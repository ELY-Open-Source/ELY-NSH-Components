//! 1663 VideoAppGrid: the video apps as a grid of keys, under a note that video plays only while parked. (compose eaaaed5c)

use ely_nsh_base::{ButtonVariant, CalloutVariant, Size, StackVariant, button, callout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VideoAppGrid`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VideoAppGridProps {
    /// The apps.
    #[prop(default)]
    pub apps: Prop<Vec<SharedString>>,
    /// Outline or quiet keys.
    #[prop(default)]
    pub variant: Prop<VideoAppGridVariant>,
}

/// The looks of [`VideoAppGrid`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VideoAppGridVariant {
    /// Outline keys.
    #[default]
    Outline,
    /// Quiet keys.
    Quiet,
}

/// What a [`VideoAppGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VideoAppGridEvent {
    /// An app was pressed.
    #[args(app)]
    Open(u32),
}

/// the video apps as a grid of keys, under a note that video plays only while parked.
#[component]
pub fn VideoAppGrid(props: VideoAppGridProps, cx: Scope<VideoAppGridEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let keys = dynamic(move || {
              let look = match props.variant.get() { VideoAppGridVariant::Outline => ButtonVariant::Outline, VideoAppGridVariant::Quiet => ButtonVariant::Quiet };
              stack().variant(StackVariant::Grid).columns(3).children(props.apps.get().into_iter().enumerate().map(move |(i, a)| button().label(a).variant(look).size(Size::Large).on_press(move || cx.emit(VideoAppGridEvent::Open(i as u32))).into_element()).collect::<Vec<_>>())
            });
            stack().variant(StackVariant::Column)
                .child(
                    callout().title(copy::VG_PARKED()).body(copy::VG_WHY()).variant(CalloutVariant::Note)
                )
                .child(
                    keys
                )
        })
    })
}
