//! 1210 PostmortemTemplate: writing up an incident: the sections to cover as steps, the write-up in Markdown, the follow-up actions as a list to fill, and a key to publish. (compose 82517136)

use ely_nsh_base::{ButtonVariant, DynamicFieldListVariant, MarkdownEditorVariant, Size, StackVariant, StepsNavVariant, button, dynamic_field_list, markdown_editor, stack, steps_nav};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PostmortemTemplate`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PostmortemTemplateProps {
    /// The write-up in Markdown.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The follow-up actions.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// Split or tabbed editor.
    #[prop(default)]
    pub variant: Prop<PostmortemTemplateVariant>,
}

/// The looks of [`PostmortemTemplate`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PostmortemTemplateVariant {
    /// Split.
    #[default]
    Split,
    /// Tabs.
    Tabs,
}

/// What a [`PostmortemTemplate`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PostmortemTemplateEvent {
    /// The write-up changed.
    #[args(text)]
    Change(String),
    /// The actions changed.
    #[args(actions)]
    Actions(Vec<String>),
    /// Publishing was asked for.
    Publish,
}

/// writing up an incident: the sections to cover as steps, the write-up in Markdown, the follow-up actions as a list to fill, and a key to publish.
#[component]
pub fn PostmortemTemplate(props: PostmortemTemplateProps, cx: Scope<PostmortemTemplateEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let section = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    steps_nav().label(copy::PM_SECTIONS()).steps(split(copy::PM_STEPS())).descriptions(split(copy::PM_STEP_HINTS())).current(Prop::bind(move || section.get())).step(copy::PM_STEP()).done(copy::PM_DONE())
                        .variant(StepsNavVariant::Row).on_change(move |i: &u32| section.set(*i))
                )
                .child(
                    markdown_editor().label(copy::PM_LABEL()).value(props.value).labels(split(copy::PM_EDITOR_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { PostmortemTemplateVariant::Split => MarkdownEditorVariant::Split, PostmortemTemplateVariant::Tabs => MarkdownEditorVariant::Tabs }))
                        .on_change(move |v: &String| cx.emit(PostmortemTemplateEvent::Change(v.clone())))
                )
                .child(
                    dynamic_field_list().title(copy::PM_ACTIONS()).item_label(copy::PM_ACTION()).items(props.actions).max(10).add(copy::PM_ADD()).limit(copy::PM_LIMIT()).actions(split(copy::PM_ACTION_KEYS())).variant(DynamicFieldListVariant::Rows)
                        .on_change(move |v: &Vec<String>| cx.emit(PostmortemTemplateEvent::Actions(v.clone())))
                )
                .child(
                    button().label(copy::PM_PUBLISH()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(PostmortemTemplateEvent::Publish))
                )
        })
    })
}
