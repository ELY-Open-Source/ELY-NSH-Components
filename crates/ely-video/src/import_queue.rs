//! 1429 ImportQueue: files waiting to come in: a drop field, the files with size and date, and a key to start the import. (compose dd463052)

use ely_nsh_base::{ButtonVariant, DropzoneVariant, FileListVariant, Size, StackVariant, button, dropzone, file_list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ImportQueue`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ImportQueueProps {
    /// The files waiting.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each file's size in bytes.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// When each file was made, as shown.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// A plate or strip drop field.
    #[prop(default)]
    pub variant: Prop<ImportQueueVariant>,
}

/// The looks of [`ImportQueue`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ImportQueueVariant {
    /// A plate.
    #[default]
    Plate,
    /// A strip.
    Strip,
}

/// What a [`ImportQueue`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImportQueueEvent {
    /// Files were dropped.
    #[args(files)]
    Drop(Vec<SharedString>),
    /// A file was taken off.
    #[args(file)]
    Remove(u32),
    /// Import was started.
    Start,
}

/// files waiting to come in: a drop field, the files with size and date, and a key to start the import.
#[component]
pub fn ImportQueue(props: ImportQueueProps, cx: Scope<ImportQueueEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    dropzone().label(copy::IQ_DROP()).labels(split(copy::IQ_DROP_WORDS())).accept(split(copy::IQ_TYPES()))
                        .variant(Prop::bind(move || match props.variant.get() { ImportQueueVariant::Plate => DropzoneVariant::Plate, ImportQueueVariant::Strip => DropzoneVariant::Strip }))
                        .on_drop(move |f: &Vec<SharedString>| cx.emit(ImportQueueEvent::Drop(f.clone())))
                )
                .child(
                    file_list().label(copy::IQ_LIST()).files(props.files).sizes(props.sizes).modified(props.dates).labels(ely_nsh_base::copy::parts_n(copy::IQ_WORDS(), 6).into_iter().map(SharedString::from).collect::<Vec<_>>()).variant(FileListVariant::Compact).on_remove(move |i: &u32| cx.emit(ImportQueueEvent::Remove(*i)))
                )
                .child(
                    button().label(copy::IQ_START()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(ImportQueueEvent::Start))
                )
        })
    })
}
