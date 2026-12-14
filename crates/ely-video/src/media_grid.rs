//! 1426 MediaGrid: the clips as a grid of pictures with name and length; one is chosen at a time. (compose dd463052)

use ely_nsh_base::{StackVariant, ThumbnailVariant, stack, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MediaGrid`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MediaGridProps {
    /// Each clip's poster frame.
    #[prop(default)]
    pub pictures: Prop<Vec<SharedString>>,
    /// The clip names.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each clip's length, as shown.
    #[prop(default)]
    pub lengths: Prop<Vec<SharedString>>,
    /// Frame or film tiles.
    #[prop(default)]
    pub variant: Prop<MediaGridVariant>,
}

/// The looks of [`MediaGrid`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MediaGridVariant {
    /// Framed tiles.
    #[default]
    Frame,
    /// Film tiles.
    Film,
}

/// What a [`MediaGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MediaGridEvent {
    /// A clip was chosen.
    #[args(clip)]
    Select(u32),
}

/// the clips as a grid of pictures with name and length; one is chosen at a time.
#[component]
pub fn MediaGrid(props: MediaGridProps, cx: Scope<MediaGridEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let chosen = signal(0u32);
            let tiles = dynamic(move || stack().variant(StackVariant::Grid).columns(4).children(props.names.get().into_iter().enumerate().map(move |(i, n)| { let at = i as u32;
              thumbnail().src(props.pictures.with(|p| p.get(i).cloned().unwrap_or_default())).label(n).duration(props.lengths.with(|l| l.get(i).cloned().unwrap_or_default())).selected(Prop::bind(move || chosen.get() == at)).announce(copy::MG_CHOSEN())
                .variant(Prop::bind(move || match props.variant.get() { MediaGridVariant::Frame => ThumbnailVariant::Frame, MediaGridVariant::Film => ThumbnailVariant::Film }))
                .on_press(move || { chosen.set(at); cx.emit(MediaGridEvent::Select(at)) }).into_element() }).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    tiles
                )
        })
    })
}
