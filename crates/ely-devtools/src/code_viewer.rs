//! 1161 CodeViewer: one file read-only: its path and line count over the code with marked lines on the rail, a copy key, and a status strip with the language, the lines and the marks. (compose 82517136)

use ely_nsh_base::{CodeBlockVariant, PanelVariant, code_block, panel, status_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CodeViewer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CodeViewerProps {
    /// The file's path.
    #[prop(default)]
    pub path: Prop<SharedString>,
    /// The file's text.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// The language name.
    #[prop(default)]
    pub language: Prop<SharedString>,
    /// Lines to mark, from 1.
    #[prop(default)]
    pub marked: Prop<Vec<u32>>,
    /// Panel or bare.
    #[prop(default)]
    pub variant: Prop<CodeViewerVariant>,
}

/// The looks of [`CodeViewer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CodeViewerVariant {
    /// A panel.
    #[default]
    Panel,
    /// Bare.
    Bare,
}

/// What a [`CodeViewer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CodeViewerEvent {
    /// The code went on the clipboard.
    Copy,
}

/// one file read-only: its path and line count over the code with marked lines on the rail, a copy key, and a status strip with the language, the lines and the marks.
#[component]
pub fn CodeViewer(props: CodeViewerProps, cx: Scope<CodeViewerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let lines = move || props.code.with(|c| c.lines().count());
            panel().title(props.path).meta(Prop::bind(move || SharedString::from(copy::CV_LINES().replace("{n}", &lines().to_string())))).variant(PanelVariant::Inset)
                .child(
                    code_block().code(props.code).title(props.language).copy(copy::CV_COPY()).marked(props.marked)
                        .variant(Prop::bind(move || match props.variant.get() { CodeViewerVariant::Panel => CodeBlockVariant::Panel, CodeViewerVariant::Bare => CodeBlockVariant::Bare }))
                        .on_copy(move || cx.emit(CodeViewerEvent::Copy))
                )
                .child(
                    status_bar().label(copy::CV_STATUS()).items(split(copy::CV_ITEMS())).message("")
                        .values(Prop::bind(move || vec![props.language.get(), SharedString::from(lines().to_string()), SharedString::from(props.marked.with(|m| m.len()).to_string())]))
                )
        })
    })
}
