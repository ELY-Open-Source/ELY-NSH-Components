//! CodeEditor: NSH's code editor in one ink, mono, with a muted line-number gutter; MarkdownEditor adds a preview.

use nsh_base::{
    editor::EditorClasses,
    text_view::{CodeBlock as Fence, TextViewClasses},
    theme,
};
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    code_block::code_block,
    form_field::named,
    tokens::{FONT_MONO, LINE, RADIUS, SPACE_SMALL, Size, focus_ring},
    typography::label,
};
use crate::alias;

/// The look of a [`CodeEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CodeEditorVariant {
    /// The source alone.
    #[default]
    Default,
    /// Markdown source with its rendered preview: beside it on desktops, under it on phones (MarkdownEditor).
    Markdown,
}

/// The props of [`CodeEditor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeEditorProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The text; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// A language name, an extension or a file name; it sets indentation and brackets.
    #[prop(default)]
    pub language: Prop<SharedString>,
    /// The look; read when it is made.
    #[prop(default)]
    pub variant: Prop<CodeEditorVariant>,
    /// Small, default or large: rows shown before it scrolls.
    #[prop(default)]
    pub size: Prop<Size>,
    /// Read only; the text stays selectable.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`CodeEditor`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CodeEditorEvent {
    /// The whole text after an edit.
    Change(SharedString),
}

/// Rows shown per step: at least, at most.
fn rows(size: Size) -> (u32, u32) {
    match size {
        Size::Small => (4, 8),
        Size::Default => (6, 16),
        Size::Large => (12, 32),
    }
}

/// One ink: NSH's token colors use several hues (A56), so highlighting is off.
fn parts() -> EditorClasses {
    let mut c = EditorClasses::default();
    c.gutter = Some("bg-background".into());
    c.line_number = Some("text-muted-foreground".into());
    c.active_line_number = Some("text-foreground".into());
    c.caret = Some("bg-primary".into());
    c.selection = Some("bg-muted".into());
    c.placeholder = Some("text-muted-foreground".into());
    c.matching_bracket = Some("border border-primary".into());
    c
}

/// NSH's keymap: arrows, Home/End, Page keys, Tab indents; Escape leaves for Tab order.
#[component]
pub fn CodeEditor(props: CodeEditorProps, cx: Scope<CodeEditorEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let surface = nsh_base::editor::editor()
        .value(move || Some(props.value.get()))
        .language(move || {
            let l = props.language.get();
            (!l.is_empty()).then_some(l)
        })
        .read_only(props.disabled)
        .highlighting(false)
        .line_numbers(true)
        .active_line(false)
        .font_family(Some(SharedString::from(FONT_MONO.family)))
        .font_size(px(13.0))
        .line_height(px(20.0))
        .min_rows(move || Some(rows(props.size.get()).0))
        .max_rows(move || Some(rows(props.size.get()).1))
        .classes(parts())
        .accessibility_label(move || Some(spoken()))
        .on_change(move |text: &SharedString| cx.emit(CodeEditorEvent::Change(text.clone())))
        .w_full()
        .rounded(RADIUS)
        .border(LINE)
        .border_color(move || theme().input)
        .focus_within(focus_ring);
    let body = view().w_full().gap(SPACE_SMALL);
    let body = if props.variant.get_untracked() == CodeEditorVariant::Markdown {
        let wide = is_desktop();
        let source = view().flex_1().min_w(px(0.0)).child(surface);
        let shown = nsh_base::text_view()
            .markdown(move || Some(props.value.get()))
            .classes(preview())
            .render_code_block(|fence: &Fence| code_block().code(fence.code.clone()))
            .flex_1()
            .min_w(px(0.0));
        let body = if wide {
            body.flex_row()
        } else {
            body.flex_col()
        };
        body.child(source).child(shown)
    } else {
        body.flex_col().child(surface)
    };
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .w_full()
        .child(label(props.label))
        .child(body)
}

/// The preview in the library's ink: links in the accent, quotes and rules muted.
fn preview() -> TextViewClasses {
    TextViewClasses {
        root: Some("text-foreground".into()),
        link: Some("text-primary underline".into()),
        blockquote: Some("border-l border-foreground pl-3 text-muted-foreground".into()),
        ..Default::default()
    }
}

alias!(
    CodeEditor,
    CodeEditorVariant::Markdown,
    #[doc = "Markdown source with its live preview."]
    MarkdownEditor
);
