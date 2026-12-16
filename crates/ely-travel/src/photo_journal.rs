//! 1840 PhotoJournal: the trip's photos: a numbered grid of them with their captions, each opening full screen to step through. (compose cd2e5442)

use ely_nsh_base::{HeadingVariant, ImageGalleryVariant, LightboxVariant, StackVariant, heading, image_gallery, lightbox, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PhotoJournal`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PhotoJournalProps {
    /// The photos.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// Each photo's caption.
    #[prop(default)]
    pub captions: Prop<Vec<SharedString>>,
    /// A grid or a strip.
    #[prop(default)]
    pub variant: Prop<PhotoJournalVariant>,
}

/// The looks of [`PhotoJournal`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PhotoJournalVariant {
    /// A grid.
    #[default]
    Grid,
    /// A strip.
    Strip,
}

/// What a [`PhotoJournal`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PhotoJournalEvent {
    /// A photo was opened.
    #[args(photo)]
    Open(u32),
}

/// the trip's photos: a numbered grid of them with their captions, each opening full screen to step through.
#[component]
pub fn PhotoJournal(props: PhotoJournalProps, cx: Scope<PhotoJournalEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = signal(None::<u32>);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::PJ_TITLE()).index(Prop::bind(move || SharedString::from(props.images.with(|i| i.len()).to_string()))).variant(HeadingVariant::Section)
                )
                .child(
                    image_gallery().label(copy::PJ_PHOTOS()).images(props.images).captions(props.captions).labels(split(copy::PJ_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { PhotoJournalVariant::Grid => ImageGalleryVariant::Grid, PhotoJournalVariant::Strip => ImageGalleryVariant::Strip }))
                        .on_open(move |i: &u32| { shown.set(Some(*i)); cx.emit(PhotoJournalEvent::Open(*i)) })
                )
                .child(
                    lightbox().open(Prop::bind(move || shown.get().is_some())).images(props.images).captions(props.captions).current(Prop::bind(move || shown.get().unwrap_or(0))).controls(split(copy::PJ_CONTROLS())).counter(copy::PJ_COUNTER()).variant(LightboxVariant::Ink)
                        .on_close(move || shown.set(None))
                )
        })
    })
}
