//! 1135 EmailTemplateEditor: the emails a workspace sends: a template picked from a menu, its subject and body edited, the placeholders it can use each with a copy key, and keys to send a test or save. (compose 3f0af7ff)

use ely_nsh_base::{ButtonVariant, CopyButtonVariant, RichTextEditorVariant, Size, StackVariant, button, copy_button, dropdown_menu, rich_text_editor, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EmailTemplateEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EmailTemplateEditorProps {
    /// The templates.
    #[prop(default)]
    pub templates: Prop<Vec<SharedString>>,
    /// Each template's subject.
    #[prop(default)]
    pub subjects: Prop<Vec<SharedString>>,
    /// Each template's body.
    #[prop(default)]
    pub bodies: Prop<Vec<SharedString>>,
    /// The placeholders a template can use.
    #[prop(default)]
    pub placeholders: Prop<Vec<SharedString>>,
    /// A docked or floating toolbar.
    #[prop(default)]
    pub variant: Prop<EmailTemplateEditorVariant>,
}

/// The looks of [`EmailTemplateEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EmailTemplateEditorVariant {
    /// Docked.
    #[default]
    Docked,
    /// Floating.
    Floating,
}

/// What a [`EmailTemplateEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EmailTemplateEditorEvent {
    /// The template was saved.
    #[args(template, subject, body)]
    Save(u32, String, String),
    /// A test send was asked for.
    #[args(template)]
    Test(u32),
}

/// the emails a workspace sends: a template picked from a menu, its subject and body edited, the placeholders it can use each with a copy key, and keys to send a test or save.
#[component]
pub fn EmailTemplateEditor(props: EmailTemplateEditorProps, cx: Scope<EmailTemplateEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pick = signal(0u32);
            let subject = signal(None::<String>);
            let text = signal(None::<String>);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = move |v: &Vec<SharedString>| v.get(pick.get() as usize).cloned().unwrap_or_default();
            let editor = dynamic(move || { let _ = pick.get(); stack().variant(StackVariant::Column)
                .child(text_field().label(copy::ET_SUBJECT()).value(props.subjects.with(at)).size(Size::Small).on_change(move |v: &String| subject.set(Some(v.clone()))))
                .child(rich_text_editor().label(copy::ET_BODY()).value(props.bodies.with(at)).placeholder(copy::ET_BODY_HINT()).tools(split(copy::ET_TOOLS())).names(split(copy::ET_TOOL_NAMES())).count(copy::ET_COUNT())
                    .variant(match props.variant.get() { EmailTemplateEditorVariant::Docked => RichTextEditorVariant::Docked, EmailTemplateEditorVariant::Floating => RichTextEditorVariant::Floating })
                    .on_change(move |v: &String| text.set(Some(v.clone()))))
                .into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    dropdown_menu().label(copy::ET_TEMPLATE()).trigger(copy::ET_TEMPLATE()).items(props.templates).value(Prop::bind(move || pick.get())).checked(copy::ET_CHECKED()).on_change(move |i: &u32| { subject.set(None); text.set(None); pick.set(*i) })
                )
                .child(
                    editor
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .children(props.placeholders.get().into_iter().map(|p| copy_button().value(p.clone()).label(SharedString::from(copy::ET_COPY().replace("{name}", &p))).variant(CopyButtonVariant::Quiet).size(Size::Small)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::ET_TEST()).variant(ButtonVariant::Outline).on_press(move || cx.emit(EmailTemplateEditorEvent::Test(pick.get())))
                        )
                        .child(
                            button().label(copy::ET_SAVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(EmailTemplateEditorEvent::Save(pick.get(), subject.get().unwrap_or_else(|| props.subjects.with(at).to_string()), text.get().unwrap_or_else(|| props.bodies.with(at).to_string()))))
                        )
                )
        })
    })
}
