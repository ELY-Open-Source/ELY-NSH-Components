//! 1390 ClipThumbnailStrip: a clip's frames in a strip: one picture every few seconds with its timecode, and the count of frames. (compose 87db3d2a)

use ely_base::{ImageGalleryVariant, StackVariant, TextVariant, image_gallery, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ClipThumbnailStrip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ClipThumbnailStripProps {
    /// The frame pictures, in order.
    #[prop(default)]
    pub frames: Prop<Vec<SharedString>>,
    /// Each frame's timecode, as shown.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A strip or a grid.
    #[prop(default)]
    pub variant: Prop<ClipThumbnailStripVariant>,
}

/// The looks of [`ClipThumbnailStrip`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ClipThumbnailStripVariant {
    /// One strip.
    #[default]
    Strip,
    /// A grid.
    Grid,
}

/// What a [`ClipThumbnailStrip`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClipThumbnailStripEvent {
    /// A frame was opened.
    #[args(frame)]
    Open(u32),
}

/// a clip's frames in a strip: one picture every few seconds with its timecode, and the count of frames.
#[component]
pub fn ClipThumbnailStrip(props: ClipThumbnailStripProps, cx: Scope<ClipThumbnailStripEvent>) -> impl IntoElement {
    let split = |s: &'static str| s.split(" | ").map(SharedString::from).collect::<Vec<_>>();
    let count = move || SharedString::from(copy::CS_COUNT.replace("{n}", &props.frames.with(|f| f.len()).to_string()));
    stack().variant(StackVariant::Column)
        .child(
            image_gallery().label(copy::CS_LABEL).images(props.frames).captions(props.times).labels(split(copy::CS_KEYS))
                .variant(Prop::bind(move || match props.variant.get() { ClipThumbnailStripVariant::Strip => ImageGalleryVariant::Strip, ClipThumbnailStripVariant::Grid => ImageGalleryVariant::Grid }))
                .on_open(move |i: &u32| cx.emit(ClipThumbnailStripEvent::Open(*i)))
        )
        .child(
            text().variant(TextVariant::Muted).text(Prop::bind(count))
        )
}
