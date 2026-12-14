//! 2138 VoiceChatIndicator: voice chat: who is talking now, the player's own mic with a mute key, and the push-to-talk key. (compose d6285785)

use ely_nsh_base::{IconButtonVariant, IconGlyph, Size, StackVariant, TypingIndicatorVariant, icon_button, kbd, label, stack, typing_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VoiceChatIndicator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VoiceChatIndicatorProps {
    /// Who is talking.
    #[prop(default)]
    pub talking: Prop<Vec<SharedString>>,
    /// The voice channel.
    #[prop(default)]
    pub channel: Prop<SharedString>,
    /// The push-to-talk key.
    #[prop(default)]
    pub keys: Prop<Vec<SharedString>>,
    /// Whether the player's mic is muted.
    #[prop(default)]
    pub muted: Prop<bool>,
    /// Dots or a bar.
    #[prop(default)]
    pub variant: Prop<VoiceChatIndicatorVariant>,
}

/// The looks of [`VoiceChatIndicator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VoiceChatIndicatorVariant {
    /// Dots.
    #[default]
    Dots,
    /// A bar.
    Bar,
}

/// What a [`VoiceChatIndicator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VoiceChatIndicatorEvent {
    /// The mic was muted or unmuted.
    #[args(muted)]
    Mute(bool),
}

/// voice chat: who is talking now, the player's own mic with a mute key, and the push-to-talk key.
#[component]
pub fn VoiceChatIndicator(props: VoiceChatIndicatorProps, cx: Scope<VoiceChatIndicatorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let off = signal(props.muted.get_untracked());
            effect(move || off.set(props.muted.get()));
            stack().variant(StackVariant::Row)
                .child(
                    label().text(props.channel).note(Prop::bind(move || SharedString::from(copy::VC_COUNT().replace("{n}", &props.talking.with(|t| t.len()).to_string()))))
                )
                .child(
                    typing_indicator().names(props.talking).labels(split(copy::VC_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { VoiceChatIndicatorVariant::Dots => TypingIndicatorVariant::Dots, VoiceChatIndicatorVariant::Bar => TypingIndicatorVariant::Bar }))
                )
                .child(
                    kbd().keys(props.keys).action(copy::VC_PUSH()).size(Size::Small)
                )
                .child(
                    icon_button().label(Prop::bind(move || SharedString::from(if off.get() { copy::VC_UNMUTE() } else { copy::VC_MUTE() }))).variant(IconButtonVariant::Outline).size(Size::Small)
                        .glyph(Prop::bind(move || if off.get() { IconGlyph::MicOff } else { IconGlyph::Mic }))
                        .on_press(move || { off.set(!off.get_untracked()); cx.emit(VoiceChatIndicatorEvent::Mute(off.get_untracked())) })
                )
        })
    })
}
