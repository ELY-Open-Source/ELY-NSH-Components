//! 0658 PhotoReviewUpload: photos added to a review: dropped or browsed into a plate, each upload shown with its share sent, a failed one retried. (compose bb3b4726)

use ely_nsh_base::{DropzoneVariant, StackVariant, UploadProgressVariant, dropzone, stack, upload_progress};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PhotoReviewUpload`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PhotoReviewUploadProps {
    /// The photos being sent.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each photo's share sent, 0 to 1.
    #[prop(default)]
    pub progress: Prop<Vec<f64>>,
    /// Each photo's state: 0 queued, 1 sending, 2 done, 3 failed.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// A plate or a strip to drop on.
    #[prop(default)]
    pub variant: Prop<PhotoReviewUploadVariant>,
}

/// The looks of [`PhotoReviewUpload`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PhotoReviewUploadVariant {
    /// A plate.
    #[default]
    Plate,
    /// A strip.
    Strip,
}

/// What a [`PhotoReviewUpload`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PhotoReviewUploadEvent {
    /// Photos were added.
    #[args(files)]
    Add(Vec<String>),
    /// A failed photo was sent again.
    #[args(index)]
    Retry(u32),
    /// A photo was cancelled.
    #[args(index)]
    Cancel(u32),
}

/// photos added to a review: dropped or browsed into a plate, each upload shown with its share sent, a failed one retried.
#[component]
pub fn PhotoReviewUpload(props: PhotoReviewUploadProps, cx: Scope<PhotoReviewUploadEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    dropzone().label(copy::PU_DROP()).labels(split(copy::PU_DROP_LABELS())).accept(split(copy::PU_ACCEPT()))
                        .variant(Prop::bind(move || match props.variant.get() { PhotoReviewUploadVariant::Plate => DropzoneVariant::Plate, PhotoReviewUploadVariant::Strip => DropzoneVariant::Strip }))
                        .on_drop(move |f: &Vec<SharedString>| cx.emit(PhotoReviewUploadEvent::Add(f.iter().map(|s| s.to_string()).collect())))
                )
                .child(
                    upload_progress().label(copy::PU_QUEUE()).files(props.files).progress(props.progress).states(props.states).labels(ely_nsh_base::copy::parts_n(copy::PU_LABELS(), 10).into_iter().map(SharedString::from).collect::<Vec<_>>()).variant(UploadProgressVariant::Stack)
                        .rates(Prop::bind(move || vec![0.0; props.files.with(|f| f.len())])).etas(Prop::bind(move || vec![0.0; props.files.with(|f| f.len())]))
                        .on_retry(move |i: &u32| cx.emit(PhotoReviewUploadEvent::Retry(*i))).on_cancel(move |i: &u32| cx.emit(PhotoReviewUploadEvent::Cancel(*i)))
                )
        })
    })
}
