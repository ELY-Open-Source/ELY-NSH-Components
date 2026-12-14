//! 2559 ScratchpadView: the agent's scratchpad: its working notes in Markdown to read or edit, with when they last changed. (compose 56501100)

use ely_nsh_base::{CaptionVariant, MarkdownEditorVariant, Size, StackVariant, caption, markdown_editor, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScratchpadView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScratchpadViewProps {
    /// The notes in Markdown.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// When they last changed.
    #[prop(default)]
    pub updated: Prop<SharedString>,
    /// Split or tabs.
    #[prop(default)]
    pub variant: Prop<ScratchpadViewVariant>,
}

/// The looks of [`ScratchpadView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScratchpadViewVariant {
    /// Split.
    #[default]
    Split,
    /// Tabs.
    Tabs,
}

/// What a [`ScratchpadView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScratchpadViewEvent {
    /// The notes were edited.
    #[args(notes)]
    Change(String),
}

/// the agent's scratchpad: its working notes in Markdown to read or edit, with when they last changed.
#[component]
pub fn ScratchpadView(props: ScratchpadViewProps, cx: Scope<ScratchpadViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    markdown_editor().label(copy::SC_TITLE()).value(props.value).labels(split(copy::SC_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ScratchpadViewVariant::Split => MarkdownEditorVariant::Split, ScratchpadViewVariant::Tabs => MarkdownEditorVariant::Tabs }))
                        .on_change(move |v: &String| cx.emit(ScratchpadViewEvent::Change(v.clone())))
                )
                .child(
                    caption().index(copy::SC_UPDATED()).text(props.updated).variant(CaptionVariant::Note)
                )
        })
    })
}
