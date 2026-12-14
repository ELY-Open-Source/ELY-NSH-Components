//! 2539 CodeOutputBlock: code the agent wrote with what it printed: the code with its file name and marked lines, a key to run it with a lamp while it runs, and the output filtered by level. (compose 56501100)

use ely_nsh_base::{CodeBlockVariant, LoadingButtonVariant, LogViewerVariant, Size, StackVariant, StatusDotVariant, code_block, loading_button, log_viewer, stack, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CodeOutputBlock`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CodeOutputBlockProps {
    /// The code.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// The file name.
    #[prop(default)]
    pub file: Prop<SharedString>,
    /// Lines to mark, from 1.
    #[prop(default)]
    pub marked: Prop<Vec<u32>>,
    /// The printed lines, each LEVEL: text.
    #[prop(default)]
    pub output: Prop<Vec<SharedString>>,
    /// Running now.
    #[prop(default)]
    pub running: Prop<bool>,
    /// A panel or bare.
    #[prop(default)]
    pub variant: Prop<CodeOutputBlockVariant>,
}

/// The looks of [`CodeOutputBlock`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CodeOutputBlockVariant {
    /// A panel.
    #[default]
    Panel,
    /// Bare.
    Bare,
}

/// What a [`CodeOutputBlock`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CodeOutputBlockEvent {
    /// Run was pressed.
    Run,
    /// The code was copied.
    Copy,
}

/// code the agent wrote with what it printed: the code with its file name and marked lines, a key to run it with a lamp while it runs, and the output filtered by level.
#[component]
pub fn CodeOutputBlock(props: CodeOutputBlockProps, cx: Scope<CodeOutputBlockEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    code_block().code(props.code).title(props.file).copy(copy::CB_COPY()).marked(props.marked)
                        .variant(Prop::bind(move || match props.variant.get() { CodeOutputBlockVariant::Panel => CodeBlockVariant::Panel, CodeOutputBlockVariant::Bare => CodeBlockVariant::Bare }))
                        .on_copy(move || cx.emit(CodeOutputBlockEvent::Copy))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            loading_button().label(copy::CB_RUN()).loading(props.running).variant(LoadingButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(CodeOutputBlockEvent::Run))
                        )
                        .child(
                            status_dot().size(Size::Small)
                                .label(Prop::bind(move || SharedString::from(if props.running.get() { copy::CB_BUSY() } else { copy::CB_IDLE() })))
                                .variant(Prop::bind(move || if props.running.get() { StatusDotVariant::Busy } else { StatusDotVariant::Online }))
                        )
                )
                .child(
                    log_viewer().label(copy::CB_OUTPUT()).lines(props.output).placeholder(copy::CB_FILTER()).levels(split(copy::CB_LEVELS())).follow(copy::CB_FOLLOW()).paused(copy::CB_PAUSED()).variant(LogViewerVariant::Console)
                )
        })
    })
}
