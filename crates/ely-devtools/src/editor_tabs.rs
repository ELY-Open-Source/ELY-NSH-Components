//! 1254 EditorTabs: the files open in an editor: a tab per file with a dot on unsaved ones, the shown file's text, and a line counting unsaved files. (compose 82517136)

use ely_nsh_base::{StackVariant, TabbedDocumentVariant, TextVariant, stack, tabbed_document, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EditorTabs`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EditorTabsProps {
    /// The open files.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each file's text.
    #[prop(default)]
    pub bodies: Prop<Vec<SharedString>>,
    /// The files with unsaved changes.
    #[prop(default)]
    pub edited: Prop<Vec<u32>>,
    /// Folder or strip tabs.
    #[prop(default)]
    pub variant: Prop<EditorTabsVariant>,
}

/// The looks of [`EditorTabs`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EditorTabsVariant {
    /// Folder tabs.
    #[default]
    Folder,
    /// A strip.
    Strip,
}

/// What a [`EditorTabs`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EditorTabsEvent {
    /// A file was shown.
    #[args(file)]
    Select(u32),
    /// A file was closed.
    #[args(file)]
    Close(u32),
    /// A new file was asked for.
    New,
}

/// the files open in an editor: a tab per file with a dot on unsaved ones, the shown file's text, and a line counting unsaved files.
#[component]
pub fn EditorTabs(props: EditorTabsProps, cx: Scope<EditorTabsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    tabbed_document().label(copy::ET_LABEL()).names(props.names).bodies(props.bodies).edited(props.edited).labels(split(copy::ET_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { EditorTabsVariant::Folder => TabbedDocumentVariant::Folder, EditorTabsVariant::Strip => TabbedDocumentVariant::Strip }))
                        .on_select(move |i: &u32| cx.emit(EditorTabsEvent::Select(*i)))
                        .on_close(move |i: &u32| cx.emit(EditorTabsEvent::Close(*i)))
                        .on_new(move || cx.emit(EditorTabsEvent::New))
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::ET_UNSAVED().replace("{n}", &props.edited.with(|e| e.len()).to_string()))))
                )
        })
    })
}
