//! 1149 KnowledgeBaseEditor: writing a help article: its title, the section it belongs in, the text in Markdown with a preview, its tags, and whether it is a draft or published. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, MarkdownEditorVariant, Size, StackVariant, button, dropdown_menu, markdown_editor, segmented_control, stack, tag_input, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`KnowledgeBaseEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct KnowledgeBaseEditorProps {
    /// The help center's sections.
    #[prop(default)]
    pub sections: Prop<Vec<SharedString>>,
    /// The article's title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The article in Markdown.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// Its tags.
    #[prop(default)]
    pub tags: Prop<Vec<SharedString>>,
    /// Edit and preview side by side or in tabs.
    #[prop(default)]
    pub variant: Prop<KnowledgeBaseEditorVariant>,
}

/// The looks of [`KnowledgeBaseEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum KnowledgeBaseEditorVariant {
    /// Side by side.
    #[default]
    Split,
    /// Tabs.
    Tabs,
}

/// What a [`KnowledgeBaseEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KnowledgeBaseEditorEvent {
    /// The article was saved: draft (0) or published (1).
    #[args(title, section, text, tags, state)]
    Save(String, u32, String, Vec<String>, u32),
}

/// writing a help article: its title, the section it belongs in, the text in Markdown with a preview, its tags, and whether it is a draft or published.
#[component]
pub fn KnowledgeBaseEditor(props: KnowledgeBaseEditorProps, cx: Scope<KnowledgeBaseEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let title = signal(None::<String>);
            let section = signal(0u32);
            let text = signal(None::<String>);
            let tags = signal(None::<Vec<SharedString>>);
            let state = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let all = move || tags.get().unwrap_or_else(|| props.tags.get());
            stack().variant(StackVariant::Column)
                .child(
                    text_field().label(copy::KB_TITLE()).value(props.title).on_change(move |v: &String| title.set(Some(v.clone())))
                )
                .child(
                    dropdown_menu().label(copy::KB_SECTION()).trigger(copy::KB_SECTION()).items(props.sections).value(Prop::bind(move || section.get())).checked(copy::KB_CHECKED()).size(Size::Small).on_change(move |i: &u32| section.set(*i))
                )
                .child(
                    markdown_editor().label(copy::KB_TEXT()).value(props.text).labels(split(copy::KB_MODES()))
                        .variant(Prop::bind(move || match props.variant.get() { KnowledgeBaseEditorVariant::Split => MarkdownEditorVariant::Split, KnowledgeBaseEditorVariant::Tabs => MarkdownEditorVariant::Tabs }))
                        .on_change(move |v: &String| text.set(Some(v.clone())))
                )
                .child(
                    tag_input().label(copy::KB_TAGS()).tags(Prop::bind(all)).add(copy::KB_ADD()).placeholder(copy::KB_TAG_HINT()).remove(copy::KB_REMOVE()).size(Size::Small)
                        .on_add(move |v: &String| { let mut a = all(); a.push(v.clone().into()); tags.set(Some(a)) }).on_remove(move |i: &u32| { let mut a = all(); if (*i as usize) < a.len() { a.remove(*i as usize); } tags.set(Some(a)) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::KB_STATE()).items(split(copy::KB_STATES())).value(Prop::bind(move || state.get())).size(Size::Small).on_change(move |i: &u32| state.set(*i))
                        )
                        .child(
                            button().label(copy::KB_SAVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(KnowledgeBaseEditorEvent::Save(title.get().unwrap_or_else(|| props.title.get().to_string()), section.get(), text.get().unwrap_or_else(|| props.text.get().to_string()), all().iter().map(|s| s.to_string()).collect(), state.get())))
                        )
                )
        })
    })
}
