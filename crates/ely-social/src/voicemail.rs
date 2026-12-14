//! 1935 Voicemail: voicemail: the messages left, the chosen one on a deck with its waveform, its transcript folded to three lines, and call-back and delete keys. (compose 514165b9)

use ely_nsh_base::{AudioPlayerVariant, ButtonVariant, ListVariant, Size, StackVariant, audio_player, button, list, stack, truncate};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`Voicemail`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VoicemailProps {
    /// Who left each message.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// When each was left.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The chosen message's audio.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The chosen message's waveform.
    #[prop(default)]
    pub peaks: Prop<Vec<f64>>,
    /// The chosen message's transcript.
    #[prop(default)]
    pub transcript: Prop<SharedString>,
    /// A deck or a strip.
    #[prop(default)]
    pub variant: Prop<VoicemailVariant>,
}

/// The looks of [`Voicemail`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VoicemailVariant {
    /// A deck.
    #[default]
    Deck,
    /// A strip.
    Strip,
}

/// What a [`Voicemail`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VoicemailEvent {
    /// A message was chosen.
    #[args(message)]
    Select(u32),
    /// The call-back key was pressed.
    Call,
    /// The message was deleted.
    Delete,
}

/// voicemail: the messages left, the chosen one on a deck with its waveform, its transcript folded to three lines, and call-back and delete keys.
#[component]
pub fn Voicemail(props: VoicemailProps, cx: Scope<VoicemailEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    list().label(copy::VO_LABEL()).items(props.names).descriptions(props.times).empty(copy::VO_EMPTY()).variant(ListVariant::Rows).size(Size::Small)
                        .on_select(move |i: &u32| { at.set(*i); cx.emit(VoicemailEvent::Select(*i)) })
                )
                .child(
                    audio_player().src(props.src).peaks(props.peaks).labels(split(copy::VO_WORDS()))
                        .title(Prop::bind(move || props.names.with(|n| n.get(at.get() as usize).cloned().unwrap_or_default())))
                        .source(Prop::bind(move || props.times.with(|t| t.get(at.get() as usize).cloned().unwrap_or_default())))
                        .variant(Prop::bind(move || match props.variant.get() { VoicemailVariant::Deck => AudioPlayerVariant::Deck, VoicemailVariant::Strip => AudioPlayerVariant::Strip }))
                )
                .child(
                    truncate().text(props.transcript).lines(3u32).more(copy::VO_MORE()).less(copy::VO_LESS())
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::VO_CALL()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(VoicemailEvent::Call))
                        )
                        .child(
                            button().label(copy::VO_DELETE()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(VoicemailEvent::Delete))
                        )
                )
        })
    })
}
