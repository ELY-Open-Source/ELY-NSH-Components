//! 1813 PhotoCarousel: a place's photos: the large one that swipes, and every photo as a strip under it that opens full screen. (compose cd2e5442)

use ely_nsh_base::{CarouselVariant, ImageGalleryVariant, StackVariant, carousel, image_gallery, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PhotoCarousel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PhotoCarouselProps {
    /// The photos.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// Each photo's caption.
    #[prop(default)]
    pub captions: Prop<Vec<SharedString>>,
    /// The photo shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Full or peeking slides.
    #[prop(default)]
    pub variant: Prop<PhotoCarouselVariant>,
}

/// The looks of [`PhotoCarousel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PhotoCarouselVariant {
    /// Full slides.
    #[default]
    Full,
    /// Peeking slides.
    Peek,
}

/// What a [`PhotoCarousel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PhotoCarouselEvent {
    /// A photo was opened.
    #[args(photo)]
    Open(u32),
}

/// a place's photos: the large one that swipes, and every photo as a strip under it that opens full screen.
#[component]
pub fn PhotoCarousel(props: PhotoCarouselProps, cx: Scope<PhotoCarouselEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = signal(props.value.get_untracked());
            effect(move || shown.set(props.value.get()));
            stack().variant(StackVariant::Column)
                .child(
                    carousel().label(copy::PH_LABEL()).images(props.images).captions(props.captions).value(Prop::bind(move || shown.get())).labels(split(copy::PH_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { PhotoCarouselVariant::Full => CarouselVariant::Full, PhotoCarouselVariant::Peek => CarouselVariant::Peek }))
                        .on_change(move |i: &u32| shown.set(*i))
                )
                .child(
                    image_gallery().label(copy::PH_ALL()).images(props.images).captions(props.captions).labels(split(copy::PH_GALLERY())).variant(ImageGalleryVariant::Strip)
                        .on_open(move |i: &u32| cx.emit(PhotoCarouselEvent::Open(*i)))
                )
        })
    })
}
