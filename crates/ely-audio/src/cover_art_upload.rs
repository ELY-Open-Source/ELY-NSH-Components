//! 1384 CoverArtUpload: a release's cover art: the picture frame to upload or replace it, the upload progress, and the size and format stores ask for. (compose 39f40aa2)

use ely_nsh_base::{DescriptionListVariant, ImageUploaderVariant, StackVariant, description_list, image_uploader, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CoverArtUpload`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CoverArtUploadProps {
    /// The cover; empty when none.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The share uploaded, 0 to 1; none when nothing uploads.
    #[prop(default)]
    pub progress: Prop<Option<f64>>,
    /// The size, format and colour space asked for.
    #[prop(default)]
    pub specs: Prop<Vec<SharedString>>,
    /// Square or wide frame.
    #[prop(default)]
    pub variant: Prop<CoverArtUploadVariant>,
}

/// The looks of [`CoverArtUpload`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CoverArtUploadVariant {
    /// A square frame.
    #[default]
    Square,
    /// A wide frame.
    Wide,
}

/// What a [`CoverArtUpload`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CoverArtUploadEvent {
    /// Upload or replace was pressed.
    Choose,
    /// Remove was pressed.
    Remove,
}

/// a release's cover art: the picture frame to upload or replace it, the upload progress, and the size and format stores ask for.
#[component]
pub fn CoverArtUpload(props: CoverArtUploadProps, cx: Scope<CoverArtUploadEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    image_uploader().label(copy::CA_LABEL()).src(props.src).progress(props.progress).labels(split(copy::CA_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { CoverArtUploadVariant::Square => ImageUploaderVariant::Square, CoverArtUploadVariant::Wide => ImageUploaderVariant::Wide }))
                        .on_choose(move || cx.emit(CoverArtUploadEvent::Choose))
                        .on_remove(move || cx.emit(CoverArtUploadEvent::Remove))
                )
                .child(
                    description_list().title(copy::CA_SPECS()).terms(split(copy::CA_TERMS())).details(props.specs).variant(DescriptionListVariant::Rows)
                )
        })
    })
}
