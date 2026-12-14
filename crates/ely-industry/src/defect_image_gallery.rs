//! 2252 DefectImageGallery: photos of defects: chips to filter by defect kind, and the photos with captions to open. (compose 0b56c0d9)

use ely_nsh_base::{ImageGalleryVariant, Size, StackVariant, chip_select, image_gallery, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DefectImageGallery`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DefectImageGalleryProps {
    /// Each photo.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// Each photo's caption.
    #[prop(default)]
    pub captions: Prop<Vec<SharedString>>,
    /// The defect kinds to filter by.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// A grid or a strip.
    #[prop(default)]
    pub variant: Prop<DefectImageGalleryVariant>,
}

/// The looks of [`DefectImageGallery`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DefectImageGalleryVariant {
    /// A grid.
    #[default]
    Grid,
    /// A strip.
    Strip,
}

/// What a [`DefectImageGallery`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DefectImageGalleryEvent {
    /// A photo was opened.
    #[args(image)]
    Open(u32),
    /// The filter changed.
    #[args(kinds)]
    Filter(Vec<String>),
}

/// photos of defects: chips to filter by defect kind, and the photos with captions to open.
#[component]
pub fn DefectImageGallery(props: DefectImageGalleryProps, cx: Scope<DefectImageGalleryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    chip_select().label(copy::DG_FILTER()).items(props.kinds).size(Size::Small).on_change(move |v: &Vec<String>| cx.emit(DefectImageGalleryEvent::Filter(v.clone())))
                )
                .child(
                    image_gallery().label(copy::DG_TITLE()).images(props.images).captions(props.captions).labels(split(copy::DG_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { DefectImageGalleryVariant::Grid => ImageGalleryVariant::Grid, DefectImageGalleryVariant::Strip => ImageGalleryVariant::Strip }))
                        .on_open(move |i: &u32| cx.emit(DefectImageGalleryEvent::Open(*i)))
                )
        })
    })
}
