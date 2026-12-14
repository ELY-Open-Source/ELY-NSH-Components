//! 2416 DocumentUploadGov: the documents a case needs: each needed paper marked received or missing with a bar for how many are in, a drop area for scans, and the files sent so far. (compose 13cd6e1b)

use ely_nsh_base::{DropzoneVariant, FileListVariant, ProgressBarVariant, Size, StackVariant, dropzone, file_list, list, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DocumentUploadGov`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DocumentUploadGovProps {
    /// The documents the case needs.
    #[prop(default)]
    pub needed: Prop<Vec<SharedString>>,
    /// The needed documents already in.
    #[prop(default)]
    pub received: Prop<Vec<u32>>,
    /// The files sent.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each file's size in bytes.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// A plate or a strip drop area.
    #[prop(default)]
    pub variant: Prop<DocumentUploadGovVariant>,
}

/// The looks of [`DocumentUploadGov`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DocumentUploadGovVariant {
    /// A plate.
    #[default]
    Plate,
    /// A strip.
    Strip,
}

/// What a [`DocumentUploadGov`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DocumentUploadGovEvent {
    /// Files were dropped.
    #[args(files)]
    Add(Vec<String>),
    /// A file was removed.
    #[args(file)]
    Remove(u32),
}

/// the documents a case needs: each needed paper marked received or missing with a bar for how many are in, a drop area for scans, and the files sent so far.
#[component]
pub fn DocumentUploadGov(props: DocumentUploadGovProps, cx: Scope<DocumentUploadGovEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let states = move || props.needed.with(|n| (0..n.len()).map(|i| SharedString::from(if props.received.with(|r| r.contains(&(i as u32))) { copy::DU_IN() } else { copy::DU_MISSING() })).collect::<Vec<_>>());
            let share = move || { let n = props.needed.with(|n| n.len()).max(1) as f64; props.received.with(|r| r.len()) as f64 / n * 100.0 };
            stack().variant(StackVariant::Column)
                .child(
                    progress_bar().label(copy::DU_PROGRESS()).value(Prop::bind(share)).format(copy::DU_FORMAT()).variant(ProgressBarVariant::Cells)
                )
                .child(
                    list().label(copy::DU_NEEDED()).items(props.needed).descriptions(Prop::bind(states)).empty(copy::DU_NONE()).size(Size::Small)
                )
                .child(
                    dropzone().label(copy::DU_DROP()).labels(split(copy::DU_DROP_WORDS())).accept(vec!["pdf".into(), "jpg".into(), "png".into()])
                        .variant(Prop::bind(move || match props.variant.get() { DocumentUploadGovVariant::Plate => DropzoneVariant::Plate, DocumentUploadGovVariant::Strip => DropzoneVariant::Strip }))
                        .on_drop(move |f: &Vec<SharedString>| cx.emit(DocumentUploadGovEvent::Add(f.iter().map(|x| x.to_string()).collect())))
                )
                .child(
                    file_list().label(copy::DU_SENT()).files(props.files).sizes(props.sizes).labels(ely_nsh_base::copy::parts_n(copy::DU_FILE_WORDS(), 6).into_iter().map(SharedString::from).collect::<Vec<_>>()).variant(FileListVariant::Compact)
                        .on_remove(move |i: &u32| cx.emit(DocumentUploadGovEvent::Remove(*i)))
                )
        })
    })
}
