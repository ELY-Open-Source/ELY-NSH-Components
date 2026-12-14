//! 1006 ContentImport: bringing in course material from elsewhere: where it comes from, a drop area for packages, each file's upload progress, any problems found in it, and a key that imports it. (compose 0ca0a536)

use ely_nsh_base::{ButtonVariant, DropzoneVariant, RadioGroupVariant, Size, StackVariant, UploadProgressVariant, ValidationSummaryVariant, button, dropzone, radio_group, stack, upload_progress, validation_summary};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ContentImport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ContentImportProps {
    /// The files being uploaded.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each file's progress, 0 to 1.
    #[prop(default)]
    pub progress: Prop<Vec<f64>>,
    /// Each file's state: 0 uploading, 1 done, 2 failed.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Problems found in the material.
    #[prop(default)]
    pub problems: Prop<Vec<SharedString>>,
    /// Plate or strip drop area.
    #[prop(default)]
    pub variant: Prop<ContentImportVariant>,
}

/// The looks of [`ContentImport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ContentImportVariant {
    /// A plate.
    #[default]
    Plate,
    /// A strip.
    Strip,
}

/// What a [`ContentImport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContentImportEvent {
    /// Another source was chosen.
    #[args(source)]
    Source(u32),
    /// Files were dropped.
    #[args(files)]
    Drop(Vec<SharedString>),
    /// A failed upload was retried.
    #[args(file)]
    Retry(u32),
    /// Importing was asked for.
    Import,
}

/// bringing in course material from elsewhere: where it comes from, a drop area for packages, each file's upload progress, any problems found in it, and a key that imports it.
#[component]
pub fn ContentImport(props: ContentImportProps, cx: Scope<ContentImportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::CI_SOURCE()).items(split(copy::CI_SOURCES())).hints(split(copy::CI_SOURCE_HINTS())).value(0).variant(RadioGroupVariant::Card).size(Size::Small)
                        .on_change(move |i: &u32| cx.emit(ContentImportEvent::Source(*i)))
                )
                .child(
                    dropzone().label(copy::CI_DROP()).labels(split(copy::CI_DROP_WORDS())).accept(split(copy::CI_ACCEPT()))
                        .variant(Prop::bind(move || match props.variant.get() { ContentImportVariant::Plate => DropzoneVariant::Plate, ContentImportVariant::Strip => DropzoneVariant::Strip }))
                        .on_drop(move |f: &Vec<SharedString>| cx.emit(ContentImportEvent::Drop(f.clone())))
                )
                .child(
                    upload_progress().label(copy::CI_UPLOADS()).files(props.files).progress(props.progress).states(props.states).labels(ely_nsh_base::copy::parts_n(copy::CI_UPLOAD_WORDS(), 10).into_iter().map(SharedString::from).collect::<Vec<_>>()).variant(UploadProgressVariant::Stack)
                        .on_retry(move |i: &u32| cx.emit(ContentImportEvent::Retry(*i)))
                )
                .child(
                    validation_summary().heading(copy::CI_PROBLEMS()).items(props.problems).label(copy::CI_PROBLEMS_LABEL()).jump(copy::CI_JUMP()).variant(ValidationSummaryVariant::Box)
                )
                .child(
                    button().label(copy::CI_IMPORT()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || props.states.with(|s| s.is_empty() || s.iter().any(|x| *x != 1)))).on_press(move || cx.emit(ContentImportEvent::Import))
                )
        })
    })
}
