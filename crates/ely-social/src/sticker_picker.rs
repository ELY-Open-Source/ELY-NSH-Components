//! 1858 StickerPicker: sticker packs in tabs over a grid of stickers, a search line on top, and the recent ones first. (compose 514165b9)

use ely_nsh_base::{ImageGalleryVariant, SearchFieldVariant, SegmentedNavVariant, Size, StackVariant, image_gallery, search_field, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StickerPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StickerPickerProps {
    /// The pack names.
    #[prop(default)]
    pub packs: Prop<Vec<SharedString>>,
    /// The stickers of the open pack.
    #[prop(default)]
    pub stickers: Prop<Vec<SharedString>>,
    /// What each sticker shows.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// A grid or a strip.
    #[prop(default)]
    pub variant: Prop<StickerPickerVariant>,
}

/// The looks of [`StickerPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StickerPickerVariant {
    /// A grid.
    #[default]
    Grid,
    /// A strip.
    Strip,
}

/// What a [`StickerPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StickerPickerEvent {
    /// A pack was opened.
    #[args(pack)]
    Pack(u32),
    /// A sticker was sent.
    #[args(sticker)]
    Pick(u32),
}

/// sticker packs in tabs over a grid of stickers, a search line on top, and the recent ones first.
#[component]
pub fn StickerPicker(props: StickerPickerProps, cx: Scope<StickerPickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(SharedString::default());
            let pack = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::SP_SEARCH()).placeholder(copy::SP_FIND()).clear(copy::SP_CLEAR()).variant(SearchFieldVariant::Quiet).size(Size::Small)
                        .on_change(move |v: &String| query.set(v.clone().into()))
                )
                .child(
                    segmented_nav().label(copy::SP_PACKS()).items(props.packs).counts(Prop::bind(move || props.packs.with(|p| vec![SharedString::default(); p.len()]))).current(pack).size(Size::Small).variant(SegmentedNavVariant::Strip)
                        .on_change(move |i: &u32| { pack.set(*i); cx.emit(StickerPickerEvent::Pack(*i)) })
                )
                .child(
                    image_gallery().label(copy::SP_LABEL())
                        .images(Prop::bind(move || { let q = query.get().to_lowercase(); props.stickers.with(|s| s.iter().zip(props.names.get()).filter(|(_, n)| n.to_lowercase().contains(&q)).map(|(s, _)| s.clone()).collect::<Vec<_>>()) }))
                        .captions(Prop::bind(move || { let q = query.get().to_lowercase(); props.names.with(|n| n.iter().filter(|n| n.to_lowercase().contains(&q)).cloned().collect::<Vec<_>>()) }))
                        .labels(vec![SharedString::from(copy::SP_OPEN())])
                        .variant(Prop::bind(move || match props.variant.get() { StickerPickerVariant::Grid => ImageGalleryVariant::Grid, StickerPickerVariant::Strip => ImageGalleryVariant::Strip }))
                        .on_open(move |i: &u32| cx.emit(StickerPickerEvent::Pick(*i)))
                )
        })
    })
}
