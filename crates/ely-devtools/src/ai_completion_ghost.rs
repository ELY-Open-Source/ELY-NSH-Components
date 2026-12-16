//! 1269 AiCompletionGhost: an AI code suggestion shown faint after the cursor: the code so far, the suggestion, which of the suggestions shows, the keys that accept, cycle or dismiss it, and the same actions as keys to press. (compose 82517136)

use ely_nsh_base::{ButtonGroupVariant, CodeVariant, KbdVariant, Size, StackVariant, TextVariant, button_group, code, kbd, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AiCompletionGhost`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AiCompletionGhostProps {
    /// The code up to the cursor.
    #[prop(default)]
    pub before: Prop<SharedString>,
    /// The suggested continuations.
    #[prop(default)]
    pub suggestions: Prop<Vec<SharedString>>,
    /// Outline or ink key caps.
    #[prop(default)]
    pub variant: Prop<AiCompletionGhostVariant>,
}

/// The looks of [`AiCompletionGhost`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AiCompletionGhostVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Ink.
    Ink,
}

/// What a [`AiCompletionGhost`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AiCompletionGhostEvent {
    /// A suggestion was accepted.
    #[args(suggestion)]
    Accept(u32),
    /// The suggestion was dismissed.
    Dismiss,
}

/// an AI code suggestion shown faint after the cursor: the code so far, the suggestion, which of the suggestions shows, the keys that accept, cycle or dismiss it, and the same actions as keys to press.
#[component]
pub fn AiCompletionGhost(props: AiCompletionGhostProps, cx: Scope<AiCompletionGhostEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0usize);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let look = move || match props.variant.get() { AiCompletionGhostVariant::Outline => KbdVariant::Outline, AiCompletionGhostVariant::Ink => KbdVariant::Ink };
            let keys = dynamic(move || { let a = split(copy::AI_ACTIONS()); stack().variant(StackVariant::Row)
                .child(kbd().keys(vec![SharedString::from("Tab")]).action(a[0].clone()).variant(look()).size(Size::Small))
                .child(kbd().keys(vec![SharedString::from("Alt"), SharedString::from("]")]).action(a.get(1).cloned().unwrap_or_default()).variant(look()).size(Size::Small))
                .child(kbd().keys(vec![SharedString::from("Esc")]).action(a.get(2).cloned().unwrap_or_default()).variant(look()).size(Size::Small)).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    code().text(props.before).variant(CodeVariant::Ink)
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || props.suggestions.with(|s| s.get(at.get()).cloned().unwrap_or_default())))
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::AI_WHICH().replace("{n}", &(at.get() + 1).to_string()).replace("{total}", &props.suggestions.with(|s| s.len()).to_string()))))
                )
                .child(
                    keys
                )
                .child(
                    button_group().label(copy::AI_LABEL()).items(split(copy::AI_ACTIONS())).variant(ButtonGroupVariant::Outline).size(Size::Small)
                        .on_press(move |i: &u32| match i { 0 => cx.emit(AiCompletionGhostEvent::Accept(at.get() as u32)), 1 => at.set((at.get() + 1) % props.suggestions.with(|s| s.len().max(1))), _ => cx.emit(AiCompletionGhostEvent::Dismiss) })
                )
        })
    })
}
