//! 2575 MemoryEditor: editing one memory: its title, whether it is about you or the project, the memory itself, its tags, and keys to save or forget it. (compose 20975926)

use ely_nsh_base::{FormVariant, InlineConfirmVariant, Size, StackVariant, form, inline_confirm, segmented_control, stack, tag_input, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MemoryEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MemoryEditorProps {
    /// The memory's title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The memory.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// Its tags.
    #[prop(default)]
    pub tags: Prop<Vec<SharedString>>,
    /// 0 you, 1 project.
    #[prop(default)]
    pub scope: Prop<u32>,
    /// A sheet or bare.
    #[prop(default)]
    pub variant: Prop<MemoryEditorVariant>,
}

/// The looks of [`MemoryEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MemoryEditorVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`MemoryEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MemoryEditorEvent {
    /// The memory was saved.
    #[args(title, text, scope)]
    Save(String, String, u32),
    /// The memory was forgotten.
    Forget,
}

/// editing one memory: its title, whether it is about you or the project, the memory itself, its tags, and keys to save or forget it.
#[component]
pub fn MemoryEditor(props: MemoryEditorProps, cx: Scope<MemoryEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let title = signal(props.title.get_untracked().to_string());
            effect(move || title.set(props.title.get().to_string()));
            let text = signal(props.text.get_untracked().to_string());
            effect(move || text.set(props.text.get().to_string()));
            let scope = signal(props.scope.get_untracked());
            effect(move || scope.set(props.scope.get()));
            stack().variant(StackVariant::Column)
                .child(
                    form().title(copy::ME_TITLE()).submit(copy::ME_SAVE())
                        .variant(Prop::bind(move || match props.variant.get() { MemoryEditorVariant::Sheet => FormVariant::Sheet, MemoryEditorVariant::Bare => FormVariant::Bare }))
                        .on_submit(move || cx.emit(MemoryEditorEvent::Save(title.get_untracked(), text.get_untracked(), scope.get_untracked())))
                        .child(
                            text_field().label(copy::ME_NAME()).value(Prop::bind(move || SharedString::from(title.get()))).on_change(move |v: &String| title.set(v.clone()))
                        )
                        .child(
                            segmented_control().label(copy::ME_SCOPE()).items(split(copy::ME_SCOPES())).value(Prop::bind(move || scope.get())).size(Size::Small).on_change(move |i: &u32| scope.set(*i))
                        )
                        .child(
                            text_area().label(copy::ME_TEXT()).placeholder(copy::ME_HINT()).max(1000u32).value(Prop::bind(move || SharedString::from(text.get()))).on_change(move |v: &String| text.set(v.clone()))
                        )
                        .child(
                            tag_input().label(copy::ME_TAGS()).tags(props.tags).add(copy::ME_ADD()).placeholder(copy::ME_TAG_HINT()).remove(copy::ME_REMOVE()).size(Size::Small)
                        )
                )
                .child(
                    inline_confirm().action(copy::ME_FORGET()).prompt(copy::ME_ASK()).confirm(copy::ME_YES()).cancel(copy::ME_NO()).done(copy::ME_DONE()).variant(InlineConfirmVariant::Danger).size(Size::Small)
                        .on_confirm(move || cx.emit(MemoryEditorEvent::Forget))
                )
        })
    })
}
