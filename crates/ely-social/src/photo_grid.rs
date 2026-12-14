//! 1886 PhotoGrid: a profile's photos as numbered plates under their count; a press opens one full screen, and a key loads the rest. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, ImageGalleryVariant, PanelVariant, StackVariant, button, image_gallery, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PhotoGrid`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PhotoGridProps {
    /// The photos.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// Each photo's caption.
    #[prop(default)]
    pub captions: Prop<Vec<SharedString>>,
    /// How many photos there are.
    #[prop(default)]
    pub total: Prop<u32>,
    /// A grid or a strip.
    #[prop(default)]
    pub variant: Prop<PhotoGridVariant>,
}

/// The looks of [`PhotoGrid`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PhotoGridVariant {
    /// A grid.
    #[default]
    Grid,
    /// A strip.
    Strip,
}

/// What a [`PhotoGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PhotoGridEvent {
    /// A photo was opened.
    #[args(photo)]
    Open(u32),
    /// More photos were asked for.
    More,
}

/// a profile's photos as numbered plates under their count; a press opens one full screen, and a key loads the rest.
#[component]
pub fn PhotoGrid(props: PhotoGridProps, cx: Scope<PhotoGridEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().variant(PanelVariant::Inset)
                .title(Prop::bind(move || SharedString::from(copy::PG_COUNT().replace("{n}", &props.total.get().to_string()))))
                .meta(Prop::bind(move || SharedString::from(copy::PG_SHOWN().replace("{n}", &props.images.with(|i| i.len()).to_string()))))
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            image_gallery().label(copy::PG_LABEL()).images(props.images).captions(props.captions).labels(split(copy::PG_WORDS()))
                                .variant(Prop::bind(move || match props.variant.get() { PhotoGridVariant::Grid => ImageGalleryVariant::Grid, PhotoGridVariant::Strip => ImageGalleryVariant::Strip }))
                                .on_open(move |i: &u32| cx.emit(PhotoGridEvent::Open(*i)))
                        )
                        .child(
                            button().label(copy::PG_MORE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(PhotoGridEvent::More))
                        )
                )
        })
    })
}
