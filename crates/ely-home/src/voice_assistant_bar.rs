//! 1536 VoiceAssistantBar: the voice bar: a key to listen, the assistant's last reply, and a field to type a request instead. (compose 7fde77d6)

use ely_nsh_base::{ComposerVariant, Size, StackVariant, TextVariant, ToggleButtonVariant, composer, stack, text, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VoiceAssistantBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VoiceAssistantBarProps {
    /// The microphone is listening.
    #[prop(default)]
    pub live: Prop<bool>,
    /// The assistant's last reply.
    #[prop(default)]
    pub reply: Prop<SharedString>,
    /// A bar or card field.
    #[prop(default)]
    pub variant: Prop<VoiceAssistantBarVariant>,
}

/// The looks of [`VoiceAssistantBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VoiceAssistantBarVariant {
    /// A bar.
    #[default]
    Bar,
    /// A card.
    Card,
}

/// What a [`VoiceAssistantBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VoiceAssistantBarEvent {
    /// Listening was switched.
    #[args(on)]
    Listen(bool),
    /// A typed request was sent.
    #[args(text)]
    Send(String),
}

/// the voice bar: a key to listen, the assistant's last reply, and a field to type a request instead.
#[component]
pub fn VoiceAssistantBar(props: VoiceAssistantBarProps, cx: Scope<VoiceAssistantBarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            toggle_button().label(copy::VA_LISTEN()).pressed(props.live).variant(ToggleButtonVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(VoiceAssistantBarEvent::Listen(*v)))
                        )
                        .child(
                            text().text(props.reply).variant(TextVariant::Muted)
                        )
                )
                .child(
                    composer().label(copy::VA_LABEL()).placeholder(copy::VA_PLACEHOLDER()).labels(split(copy::VA_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { VoiceAssistantBarVariant::Bar => ComposerVariant::Bar, VoiceAssistantBarVariant::Card => ComposerVariant::Card }))
                        .on_send(move |t: &String| cx.emit(VoiceAssistantBarEvent::Send(t.clone())))
                )
        })
    })
}
