//! 1962 InlineGallery: a set of pictures inside a story: numbered plates in a strip or grid with a count, each opening in the lightbox. (compose 91068e5b)

use ely_nsh_base::{BadgeVariant, HeadingVariant, ImageGalleryVariant, Size, StackVariant, badge, heading, image_gallery, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InlineGallery`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InlineGalleryProps {
    /// What the set shows.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The pictures.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// Each picture's caption.
    #[prop(default)]
    pub captions: Prop<Vec<SharedString>>,
    /// A strip or grid.
    #[prop(default)]
    pub variant: Prop<InlineGalleryVariant>,
}

/// The looks of [`InlineGallery`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InlineGalleryVariant {
    /// A strip.
    #[default]
    Strip,
    /// A grid.
    Grid,
}

/// What a [`InlineGallery`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InlineGalleryEvent {
    /// A picture was opened.
    #[args(picture)]
    Open(u32),
}

/// a set of pictures inside a story: numbered plates in a strip or grid with a count, each opening in the lightbox.
#[component]
pub fn InlineGallery(props: InlineGalleryProps, cx: Scope<InlineGalleryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.title).variant(HeadingVariant::Section)
                        )
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(copy::IG_COUNT().replace("{n}", &props.images.with(|i| i.len()).to_string())))).variant(BadgeVariant::Outline).size(Size::Small)
                        )
                )
                .child(
                    image_gallery().label(props.title).images(props.images).captions(props.captions).labels(split(copy::IG_KEYS()))
                        .variant(Prop::bind(move || match props.variant.get() { InlineGalleryVariant::Strip => ImageGalleryVariant::Strip, InlineGalleryVariant::Grid => ImageGalleryVariant::Grid }))
                        .on_open(move |i: &u32| cx.emit(InlineGalleryEvent::Open(*i)))
                )
        })
    })
}
