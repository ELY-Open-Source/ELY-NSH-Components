//! 2577 PromptLibrary: saved prompts: each prompt with its version, the one picked shown in full, and a key to use it. (compose 56501100)

use ely_nsh_base::{ButtonVariant, CodeBlockVariant, ListVariant, Size, StackVariant, button, code_block, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PromptLibrary`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PromptLibraryProps {
    /// Each prompt's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each prompt's version.
    #[prop(default)]
    pub versions: Prop<Vec<SharedString>>,
    /// Each prompt's text.
    #[prop(default)]
    pub texts: Prop<Vec<SharedString>>,
    /// A panel or bare.
    #[prop(default)]
    pub variant: Prop<PromptLibraryVariant>,
}

/// The looks of [`PromptLibrary`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PromptLibraryVariant {
    /// A panel.
    #[default]
    Panel,
    /// Bare.
    Bare,
}

/// What a [`PromptLibrary`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PromptLibraryEvent {
    /// A prompt was used.
    #[args(prompt)]
    Use(u32),
}

/// saved prompts: each prompt with its version, the one picked shown in full, and a key to use it.
#[component]
pub fn PromptLibrary(props: PromptLibraryProps, cx: Scope<PromptLibraryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pick = signal(0u32);
            let at = move |v: Prop<Vec<SharedString>>| v.with(|l| l.get(pick.get() as usize).cloned().unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    list().label(copy::PY_TITLE()).items(props.names).descriptions(props.versions).empty(copy::PY_EMPTY()).variant(ListVariant::Rows).size(Size::Small).on_select(move |i: &u32| pick.set(*i))
                )
                .child(
                    code_block().code(Prop::bind(move || at(props.texts))).copy(copy::PY_COPY())
                        .title(Prop::bind(move || SharedString::from(copy::PY_FILE().replace("{name}", &at(props.names)).replace("{version}", &at(props.versions)))))
                        .variant(Prop::bind(move || match props.variant.get() { PromptLibraryVariant::Panel => CodeBlockVariant::Panel, PromptLibraryVariant::Bare => CodeBlockVariant::Bare }))
                )
                .child(
                    button().label(copy::PY_USE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(PromptLibraryEvent::Use(pick.get_untracked())))
                )
        })
    })
}
