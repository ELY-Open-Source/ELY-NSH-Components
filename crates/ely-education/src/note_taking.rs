//! 0939 NoteTaking: a learner's notes on a lesson: a Markdown editor with edit and preview, tags that file the note, the lesson it hangs on, and a key that saves it. (compose 0ca0a536)

use ely_nsh_base::{ButtonVariant, CaptionVariant, MarkdownEditorVariant, Size, StackVariant, TagInputVariant, button, caption, markdown_editor, stack, tag_input};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NoteTaking`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NoteTakingProps {
    /// The lesson the note is on.
    #[prop(default)]
    pub lesson: Prop<SharedString>,
    /// The note, in Markdown.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The note's tags.
    #[prop(default)]
    pub tags: Prop<Vec<SharedString>>,
    /// Split or tabbed editor.
    #[prop(default)]
    pub variant: Prop<NoteTakingVariant>,
}

/// The looks of [`NoteTaking`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NoteTakingVariant {
    /// Split panes.
    #[default]
    Split,
    /// Tabs.
    Tabs,
}

/// What a [`NoteTaking`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NoteTakingEvent {
    /// The note was saved.
    #[args(note)]
    Save(String),
}

/// a learner's notes on a lesson: a Markdown editor with edit and preview, tags that file the note, the lesson it hangs on, and a key that saves it.
#[component]
pub fn NoteTaking(props: NoteTakingProps, cx: Scope<NoteTakingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let note = signal(String::new());
            effect(move || note.set(props.value.get().to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    caption().text(props.lesson).index(copy::NT_ON()).variant(CaptionVariant::Note)
                )
                .child(
                    markdown_editor().label(copy::NT_LABEL()).value(props.value).labels(split(copy::NT_MODES()))
                        .variant(Prop::bind(move || match props.variant.get() { NoteTakingVariant::Split => MarkdownEditorVariant::Split, NoteTakingVariant::Tabs => MarkdownEditorVariant::Tabs }))
                        .on_change(move |v: &String| note.set(v.clone()))
                )
                .child(
                    tag_input().label(copy::NT_TAGS()).tags(props.tags).add(copy::NT_ADD()).placeholder(copy::NT_TAG_HINT()).remove(copy::NT_REMOVE()).variant(TagInputVariant::Outline).size(Size::Small)
                )
                .child(
                    button().label(copy::NT_SAVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(NoteTakingEvent::Save(note.get())))
                )
        })
    })
}
