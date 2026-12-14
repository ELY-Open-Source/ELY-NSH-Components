//! 2088 InteractPrompt: what the player can do with the thing in front of them: the key or button to press, the action, and a ring that fills while it is held. (compose d6285785)

use ely_nsh_base::{ButtonVariant, HoldButtonVariant, KbdVariant, Size, StackVariant, button, hold_button, kbd, stack};
use nsh_core::prelude::*;

/// The props of [`InteractPrompt`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InteractPromptProps {
    /// The key or keys to press.
    #[prop(default)]
    pub keys: Prop<Vec<SharedString>>,
    /// What it does.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// Tap or hold.
    #[prop(default)]
    pub variant: Prop<InteractPromptVariant>,
}

/// The looks of [`InteractPrompt`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InteractPromptVariant {
    /// A tap.
    #[default]
    Tap,
    /// A hold.
    Hold,
}

/// What a [`InteractPrompt`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InteractPromptEvent {
    /// The action was taken.
    Act,
}

/// what the player can do with the thing in front of them: the key or button to press, the action, and a ring that fills while it is held.
#[component]
pub fn InteractPrompt(props: InteractPromptProps, cx: Scope<InteractPromptEvent>) -> impl IntoElement {
    stack().variant(StackVariant::Row)
        .child(
            kbd().keys(props.keys).action(props.action).variant(KbdVariant::Ink)
        )
        .child(
            dynamic(move || match props.variant.get() {
                InteractPromptVariant::Tap => button().label(props.action.get()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(InteractPromptEvent::Act)).into_element(),
                InteractPromptVariant::Hold => hold_button().label(props.action.get()).variant(HoldButtonVariant::Confirm).size(Size::Small).on_confirm(move || cx.emit(InteractPromptEvent::Act)).into_element(),
                })
        )
}
