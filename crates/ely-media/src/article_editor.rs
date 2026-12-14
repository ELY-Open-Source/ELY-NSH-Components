//! 2053 ArticleEditor: writing a story: the headline, the standfirst, the body in a formatted editor, the section and tags, and keys to save a draft or send for edit. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, RichTextEditorVariant, SelectItem, Size, StackVariant, TagInputVariant, TextAreaVariant, button, rich_text_editor, select, stack, tag_input, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ArticleEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ArticleEditorProps {
    /// The headline at first.
    #[prop(default)]
    pub headline: Prop<SharedString>,
    /// The body at first.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The sections it can go in.
    #[prop(default)]
    pub sections: Prop<Vec<SharedString>>,
    /// Its tags at first.
    #[prop(default)]
    pub tags: Prop<Vec<SharedString>>,
    /// Docked or floating format keys.
    #[prop(default)]
    pub variant: Prop<ArticleEditorVariant>,
}

/// The looks of [`ArticleEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ArticleEditorVariant {
    /// Docked keys.
    #[default]
    Docked,
    /// Floating keys.
    Floating,
}

/// What a [`ArticleEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ArticleEditorEvent {
    /// A draft was saved.
    #[args(headline)]
    Save(String),
    /// It was sent for edit.
    #[args(headline)]
    Submit(String),
}

/// writing a story: the headline, the standfirst, the body in a formatted editor, the section and tags, and keys to save a draft or send for edit.
#[component]
pub fn ArticleEditor(props: ArticleEditorProps, cx: Scope<ArticleEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let head = signal(SharedString::default());
            let typed = signal(false);
            let title = move || if typed.get() { head.get() } else { props.headline.get() };
            let section = signal(None::<SharedString>);
            stack().variant(StackVariant::Column)
                .child(
                    text_field().label(copy::AE_HEADLINE()).placeholder(copy::AE_HEADLINE_HINT()).value(Prop::bind(move || title())).size(Size::Large)
                        .on_change(move |v: &String| { typed.set(true); head.set(v.clone().into()) })
                )
                .child(
                    text_area().label(copy::AE_STANDFIRST()).placeholder(copy::AE_STANDFIRST_HINT()).max(240u32).variant(TextAreaVariant::Grow)
                )
                .child(
                    rich_text_editor().label(copy::AE_BODY()).value(props.body).placeholder(copy::AE_BODY_HINT()).tools(split(copy::AE_TOOLS())).names(split(copy::AE_TOOL_NAMES())).count(copy::AE_WORDS())
                        .variant(Prop::bind(move || match props.variant.get() { ArticleEditorVariant::Docked => RichTextEditorVariant::Docked, ArticleEditorVariant::Floating => RichTextEditorVariant::Floating }))
                )
                .child(
                    select().label(copy::AE_SECTION()).placeholder(copy::AE_SECTION_HINT()).clear(copy::AE_CLEAR()).value(Prop::bind(move || section.get())).size(Size::Small)
                        .items(Prop::bind(move || props.sections.with(|s| s.iter().map(|n| SelectItem::new(n.clone(), n.clone())).collect::<Vec<_>>())))
                        .on_change(move |v: &String| section.set(Some(v.clone().into())))
                )
                .child(
                    tag_input().label(copy::AE_TAGS()).tags(props.tags).add(copy::AE_ADD_TAG()).placeholder(copy::AE_TAG_HINT()).remove(copy::AE_REMOVE_TAG()).variant(TagInputVariant::Outline).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::AE_SAVE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(ArticleEditorEvent::Save(title().to_string())))
                        )
                        .child(
                            button().label(copy::AE_SUBMIT()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ArticleEditorEvent::Submit(title().to_string())))
                        )
                )
        })
    })
}
