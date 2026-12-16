//! 2543 SystemPromptEditor: the system prompt: the text with an estimate of its tokens, the variables it fills in, whether it is saved, and a key to save it. (compose 20975926)

use ely_nsh_base::{ButtonVariant, LedIndicatorVariant, Size, StackVariant, TagInputVariant, TextAreaVariant, button, led_indicator, stack, tag_input, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SystemPromptEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SystemPromptEditorProps {
    /// The prompt as saved.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The variables it uses.
    #[prop(default)]
    pub variables: Prop<Vec<SharedString>>,
    /// The most characters.
    #[prop(default)]
    pub max: Prop<u32>,
    /// The text on screen is saved.
    #[prop(default)]
    pub saved: Prop<bool>,
    /// Fixed or growing.
    #[prop(default)]
    pub variant: Prop<SystemPromptEditorVariant>,
}

/// The looks of [`SystemPromptEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SystemPromptEditorVariant {
    /// A fixed height.
    #[default]
    Fixed,
    /// Grows with the text.
    Grow,
}

/// What a [`SystemPromptEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SystemPromptEditorEvent {
    /// The prompt was saved.
    #[args(prompt)]
    Save(String),
    /// A variable was added.
    #[args(name)]
    Variable(String),
}

/// the system prompt: the text with an estimate of its tokens, the variables it fills in, whether it is saved, and a key to save it.
#[component]
pub fn SystemPromptEditor(props: SystemPromptEditorProps, cx: Scope<SystemPromptEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let draft = signal(props.value.get_untracked().to_string());
            effect(move || draft.set(props.value.get().to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    text_area().label(copy::SY_LABEL()).placeholder(copy::SY_HINT()).max(props.max).value(Prop::bind(move || SharedString::from(draft.get())))
                        .hint(Prop::bind(move || SharedString::from(copy::SY_TOKENS().replace("{n}", &(draft.with(|d| d.chars().count()) / 4).to_string()))))
                        .variant(Prop::bind(move || match props.variant.get() { SystemPromptEditorVariant::Fixed => TextAreaVariant::Fixed, SystemPromptEditorVariant::Grow => TextAreaVariant::Grow }))
                        .on_change(move |v: &String| draft.set(v.clone()))
                )
                .child(
                    tag_input().label(copy::SY_VARS()).tags(props.variables).add(copy::SY_ADD()).placeholder(copy::SY_VAR_HINT()).remove(copy::SY_REMOVE()).variant(TagInputVariant::Outline).size(Size::Small)
                        .on_add(move |t: &String| cx.emit(SystemPromptEditorEvent::Variable(t.clone())))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(copy::SY_STATE()).lit(props.saved).on(copy::SY_SAVED()).off(copy::SY_DIRTY()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                        )
                        .child(
                            button().label(copy::SY_SAVE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(SystemPromptEditorEvent::Save(draft.get_untracked())))
                        )
                )
        })
    })
}
