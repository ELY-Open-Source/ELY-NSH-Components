//! 0615 CategoryTiles: the departments as a grid of captioned photo tiles under a heading; a tile opens its department. (compose bb3b4726)

use ely_nsh_base::{HeadingVariant, ImageGalleryVariant, StackVariant, heading, image_gallery, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CategoryTiles`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CategoryTilesProps {
    /// Each department's photo.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// Each department's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// A grid or a strip.
    #[prop(default)]
    pub variant: Prop<CategoryTilesVariant>,
}

/// The looks of [`CategoryTiles`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CategoryTilesVariant {
    /// Tiles in a grid.
    #[default]
    Grid,
    /// Tiles in a strip.
    Strip,
}

/// What a [`CategoryTiles`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CategoryTilesEvent {
    /// A department was opened.
    #[args(index)]
    Open(u32),
}

/// the departments as a grid of captioned photo tiles under a heading; a tile opens its department.
#[component]
pub fn CategoryTiles(props: CategoryTilesProps, cx: Scope<CategoryTilesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::CT_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    image_gallery().label(copy::CT_TITLE()).images(props.images).captions(props.names).labels(split(copy::CT_CONTROLS()))
                        .variant(Prop::bind(move || match props.variant.get() { CategoryTilesVariant::Grid => ImageGalleryVariant::Grid, CategoryTilesVariant::Strip => ImageGalleryVariant::Strip }))
                        .on_open(move |i: &u32| cx.emit(CategoryTilesEvent::Open(*i)))
                )
        })
    })
}
