//! 2529 StreamingMessage: a reply still being written: the text so far with the speed in tokens a second, a lamp lit while it streams, and a key to stop it. (compose 56501100)

use ely_nsh_base::{ButtonVariant, LedIndicatorVariant, MessageBubbleVariant, Size, StackVariant, button, led_indicator, message_bubble, stack, typing_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StreamingMessage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StreamingMessageProps {
    /// Who writes it.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// The text so far.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// Still streaming.
    #[prop(default)]
    pub running: Prop<bool>,
    /// Tokens a second.
    #[prop(default)]
    pub tokens: Prop<f64>,
    /// A bubble or a note.
    #[prop(default)]
    pub variant: Prop<StreamingMessageVariant>,
}

/// The looks of [`StreamingMessage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StreamingMessageVariant {
    /// A bubble.
    #[default]
    Bubble,
    /// A system note.
    Note,
}

/// What a [`StreamingMessage`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StreamingMessageEvent {
    /// Stop was pressed.
    Stop,
}

/// a reply still being written: the text so far with the speed in tokens a second, a lamp lit while it streams, and a key to stop it.
#[component]
pub fn StreamingMessage(props: StreamingMessageProps, cx: Scope<StreamingMessageEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    message_bubble().text(props.text).author(props.author)
                        .time(Prop::bind(move || SharedString::from(copy::SM_RATE().replace("{n}", &format!("{:.0}", props.tokens.get())))))
                        .variant(Prop::bind(move || match props.variant.get() { StreamingMessageVariant::Bubble => MessageBubbleVariant::Incoming, StreamingMessageVariant::Note => MessageBubbleVariant::System }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            typing_indicator().names(Prop::bind(move || if props.running.get() { vec![props.author.get()] } else { Vec::new() })).labels(split(copy::SM_TYPING())).size(Size::Small)
                        )
                        .child(
                            led_indicator().label(copy::SM_STATE()).lit(props.running).on(copy::SM_LIVE()).off(copy::SM_DONE()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                        )
                        .child(
                            button().label(copy::SM_STOP()).variant(ButtonVariant::Outline).size(Size::Small).disabled(Prop::bind(move || !props.running.get()))
                                .on_press(move || cx.emit(StreamingMessageEvent::Stop))
                        )
                )
        })
    })
}
