//! 0554 IncomeVerificationUpload: proving income: the papers needed listed, files dropped onto a plate, each one's upload tracked with retry and cancel. (compose e926d1c2)

use ely_nsh_base::{DropzoneVariant, ListVariant, Size, StackVariant, UploadProgressVariant, dropzone, list, stack, upload_progress};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IncomeVerificationUpload`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IncomeVerificationUploadProps {
    /// The files sent so far.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each file's share sent, 0 to 1.
    #[prop(default)]
    pub progress: Prop<Vec<f64>>,
    /// Each file's state: 0 queued, 1 uploading, 2 done, 3 failed.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// A plate or a strip.
    #[prop(default)]
    pub variant: Prop<IncomeVerificationUploadVariant>,
}

/// The looks of [`IncomeVerificationUpload`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IncomeVerificationUploadVariant {
    /// A drop plate.
    #[default]
    Plate,
    /// A drop strip.
    Strip,
}

/// What a [`IncomeVerificationUpload`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IncomeVerificationUploadEvent {
    /// Files were dropped.
    #[args(files)]
    Drop(Vec<SharedString>),
    /// A failed file was retried.
    #[args(index)]
    Retry(u32),
    /// An upload was cancelled.
    #[args(index)]
    Cancel(u32),
}

/// proving income: the papers needed listed, files dropped onto a plate, each one's upload tracked with retry and cancel.
#[component]
pub fn IncomeVerificationUpload(props: IncomeVerificationUploadProps, cx: Scope<IncomeVerificationUploadEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    list().label(copy::IU_NEEDED()).items(split(copy::IU_PAPERS())).descriptions(split(copy::IU_PAPER_HINTS())).variant(ListVariant::Index).size(Size::Small)
                )
                .child(
                    dropzone().label(copy::IU_DROP()).labels(split(copy::IU_DROP_WORDS())).accept(vec!["pdf".into(), "jpg".into(), "png".into()])
                        .variant(Prop::bind(move || match props.variant.get() { IncomeVerificationUploadVariant::Plate => DropzoneVariant::Plate, IncomeVerificationUploadVariant::Strip => DropzoneVariant::Strip }))
                        .on_drop(move |f: &Vec<SharedString>| cx.emit(IncomeVerificationUploadEvent::Drop(f.clone())))
                )
                .child(
                    upload_progress().label(copy::IU_QUEUE()).files(props.files).progress(props.progress).states(props.states).labels(ely_nsh_base::copy::parts_n(copy::IU_UPLOAD_WORDS(), 10).into_iter().map(SharedString::from).collect::<Vec<_>>()).variant(UploadProgressVariant::Stack)
                        .on_retry(move |i: &u32| cx.emit(IncomeVerificationUploadEvent::Retry(*i)))
                        .on_cancel(move |i: &u32| cx.emit(IncomeVerificationUploadEvent::Cancel(*i)))
                )
        })
    })
}
