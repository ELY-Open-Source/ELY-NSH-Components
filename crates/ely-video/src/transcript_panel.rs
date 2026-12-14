//! 1479 TranscriptPanel: the transcript of an interview by speaker and time, and a key to export it. (compose dd463052)

use ely_nsh_base::{ButtonVariant, ChatThreadVariant, Size, StackVariant, button, chat_thread, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TranscriptPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TranscriptPanelProps {
    /// Each line's speaker.
    #[prop(default)]
    pub speakers: Prop<Vec<SharedString>>,
    /// The lines, in order.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Each line's timecode.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The speaker on this side.
    #[prop(default)]
    pub host: Prop<SharedString>,
    /// A log or bubbles.
    #[prop(default)]
    pub variant: Prop<TranscriptPanelVariant>,
}

/// The looks of [`TranscriptPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TranscriptPanelVariant {
    /// A log.
    #[default]
    Log,
    /// Bubbles.
    Bubbles,
}

/// What a [`TranscriptPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TranscriptPanelEvent {
    /// Export was pressed.
    Export,
}

/// the transcript of an interview by speaker and time, and a key to export it.
#[component]
pub fn TranscriptPanel(props: TranscriptPanelProps, cx: Scope<TranscriptPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    chat_thread().label(copy::TR_LABEL()).authors(props.speakers).messages(props.lines).times(props.times).me(props.host).labels(split(copy::TR_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { TranscriptPanelVariant::Log => ChatThreadVariant::Log, TranscriptPanelVariant::Bubbles => ChatThreadVariant::Bubbles }))
                )
                .child(
                    button().label(copy::TR_EXPORT()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(TranscriptPanelEvent::Export))
                )
        })
    })
}
