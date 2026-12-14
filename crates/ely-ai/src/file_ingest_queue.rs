//! 2583 FileIngestQueue: files going into a knowledge base: a drop area for the file types taken, then each file with its state, progress, speed and time left, to retry or cancel. (compose 56501100)

use ely_nsh_base::{DropzoneVariant, PanelVariant, UploadProgressVariant, dropzone, panel, upload_progress};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FileIngestQueue`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FileIngestQueueProps {
    /// Each file.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// How far each is, 0 to 1.
    #[prop(default)]
    pub progress: Prop<Vec<f64>>,
    /// 0 queued, 1 ingesting, 2 done, 3 failed.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Bytes a second for each.
    #[prop(default)]
    pub rates: Prop<Vec<f64>>,
    /// Seconds left for each.
    #[prop(default)]
    pub etas: Prop<Vec<f64>>,
    /// A plate or a strip.
    #[prop(default)]
    pub variant: Prop<FileIngestQueueVariant>,
}

/// The looks of [`FileIngestQueue`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FileIngestQueueVariant {
    /// A plate.
    #[default]
    Plate,
    /// A strip.
    Strip,
}

/// What a [`FileIngestQueue`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FileIngestQueueEvent {
    /// Files were dropped.
    #[args(files)]
    Drop(Vec<SharedString>),
    /// A file was retried.
    #[args(file)]
    Retry(u32),
    /// A file was cancelled.
    #[args(file)]
    Cancel(u32),
}

/// files going into a knowledge base: a drop area for the file types taken, then each file with its state, progress, speed and time left, to retry or cancel.
#[component]
pub fn FileIngestQueue(props: FileIngestQueueProps, cx: Scope<FileIngestQueueEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::FI_TITLE()).meta(Prop::bind(move || SharedString::from(props.files.with(|f| f.len()).to_string()))).variant(PanelVariant::Inset)
                .child(
                    dropzone().label(copy::FI_DROP()).labels(split(copy::FI_DROP_WORDS())).accept(split(copy::FI_TYPES()))
                        .variant(Prop::bind(move || match props.variant.get() { FileIngestQueueVariant::Plate => DropzoneVariant::Plate, FileIngestQueueVariant::Strip => DropzoneVariant::Strip }))
                        .on_drop(move |f: &Vec<SharedString>| cx.emit(FileIngestQueueEvent::Drop(f.clone())))
                )
                .child(
                    upload_progress().label(copy::FI_TITLE()).files(props.files).progress(props.progress).states(props.states).rates(props.rates).etas(props.etas).labels(ely_nsh_base::copy::parts_n(copy::FI_WORDS(), 10).into_iter().map(SharedString::from).collect::<Vec<_>>()).variant(UploadProgressVariant::Stack)
                        .on_retry(move |i: &u32| cx.emit(FileIngestQueueEvent::Retry(*i)))
                        .on_cancel(move |i: &u32| cx.emit(FileIngestQueueEvent::Cancel(*i)))
                )
        })
    })
}
