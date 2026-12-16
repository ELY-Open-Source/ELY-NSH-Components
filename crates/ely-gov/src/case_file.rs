//! 2493 CaseFile: a case file: the case's fields by section in an inspector, and the attached documents to open. (compose 5fb7f096)

use ely_nsh_base::{FileListVariant, HeadingVariant, InspectorEvent, InspectorVariant, StackVariant, file_list, heading, inspector, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CaseFile`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CaseFileProps {
    /// The case number and title.
    #[prop(default)]
    pub case: Prop<SharedString>,
    /// How many fields each section holds.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// The field names.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// The field values.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The attached documents.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each document's size in bytes.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// A panel or flush.
    #[prop(default)]
    pub variant: Prop<CaseFileVariant>,
}

/// The looks of [`CaseFile`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CaseFileVariant {
    /// A panel.
    #[default]
    Panel,
    /// Flush.
    Flush,
}

/// What a [`CaseFile`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CaseFileEvent {
    /// A field was changed.
    #[args(field, value)]
    Edit(u32, String),
    /// A document was opened.
    #[args(document)]
    Open(u32),
}

/// a case file: the case's fields by section in an inspector, and the attached documents to open.
#[component]
pub fn CaseFile(props: CaseFileProps, cx: Scope<CaseFileEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.case).variant(HeadingVariant::Title)
                )
                .child(
                    inspector().label(copy::KF_DETAILS()).sections(split(copy::KF_SECTIONS())).counts(props.counts).fields(props.fields).values(props.values).empty(copy::KF_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { CaseFileVariant::Panel => InspectorVariant::Panel, CaseFileVariant::Flush => InspectorVariant::Flush }))
                        .on_change(move |e: &InspectorEvent| { let InspectorEvent::Change(i, v) = e; cx.emit(CaseFileEvent::Edit(*i, v.to_string())) })
                )
                .child(
                    file_list().label(copy::KF_FILES()).files(props.files).sizes(props.sizes).labels(ely_nsh_base::copy::parts_n(copy::KF_FILE_WORDS(), 6).into_iter().map(SharedString::from).collect::<Vec<_>>()).variant(FileListVariant::Table)
                        .on_open(move |i: &u32| cx.emit(CaseFileEvent::Open(*i)))
                )
        })
    })
}
