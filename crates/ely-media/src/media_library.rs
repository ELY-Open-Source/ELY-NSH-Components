//! 2056 MediaLibrary: the newsroom's pictures and clips: a search, a kind filter, the assets in a grid with captions, and a drop area to add more. (compose 91068e5b)

use ely_nsh_base::{ChipSelectVariant, DropzoneVariant, ImageGalleryVariant, SearchFieldVariant, Size, StackVariant, chip_select, dropzone, image_gallery, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MediaLibrary`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MediaLibraryProps {
    /// The assets.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// Each one's caption.
    #[prop(default)]
    pub captions: Prop<Vec<SharedString>>,
    /// A grid or a strip.
    #[prop(default)]
    pub variant: Prop<MediaLibraryVariant>,
}

/// The looks of [`MediaLibrary`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MediaLibraryVariant {
    /// A grid.
    #[default]
    Grid,
    /// A strip.
    Strip,
}

/// What a [`MediaLibrary`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MediaLibraryEvent {
    /// The search was sent.
    #[args(query)]
    Search(String),
    /// The kind filter changed.
    #[args(kinds)]
    Kind(Vec<String>),
    /// An asset was opened.
    #[args(asset)]
    Open(u32),
    /// Files were dropped.
    #[args(files)]
    Upload(Vec<String>),
}

/// the newsroom's pictures and clips: a search, a kind filter, the assets in a grid with captions, and a drop area to add more.
#[component]
pub fn MediaLibrary(props: MediaLibraryProps, cx: Scope<MediaLibraryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let kinds = signal(Vec::<SharedString>::new());
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::ML_SEARCH()).placeholder(copy::ML_SEARCH_HINT()).clear(copy::ML_CLEAR()).variant(SearchFieldVariant::Quiet).size(Size::Small)
                        .on_submit(move |q: &String| cx.emit(MediaLibraryEvent::Search(q.clone())))
                )
                .child(
                    chip_select().label(copy::ML_KINDS()).items(split(copy::ML_KIND_NAMES())).value(Prop::bind(move || kinds.get())).variant(ChipSelectVariant::Outline).size(Size::Small)
                        .on_change(move |v: &Vec<String>| { kinds.set(v.iter().map(|s| SharedString::from(s.clone())).collect()); cx.emit(MediaLibraryEvent::Kind(v.clone())) })
                )
                .child(
                    image_gallery().label(copy::ML_LABEL()).images(props.images).captions(props.captions).labels(split(copy::ML_KEYS()))
                        .variant(Prop::bind(move || match props.variant.get() { MediaLibraryVariant::Grid => ImageGalleryVariant::Grid, MediaLibraryVariant::Strip => ImageGalleryVariant::Strip }))
                        .on_open(move |i: &u32| cx.emit(MediaLibraryEvent::Open(*i)))
                )
                .child(
                    dropzone().label(copy::ML_DROP()).labels(split(copy::ML_DROP_KEYS())).accept(split(copy::ML_ACCEPT())).variant(DropzoneVariant::Strip)
                        .on_drop(move |f: &Vec<SharedString>| cx.emit(MediaLibraryEvent::Upload(f.iter().map(|s| s.to_string()).collect())))
                )
        })
    })
}
