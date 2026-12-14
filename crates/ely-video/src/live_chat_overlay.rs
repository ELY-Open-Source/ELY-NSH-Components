//! 1488 LiveChatOverlay: the chat over the stream: the latest messages with their author, a chip for slow mode, and the box to write as the host. (compose dd463052)

use ely_nsh_base::{ComposerVariant, MessageBubbleVariant, Size, StackVariant, ToggleChipVariant, composer, message_bubble, stack, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LiveChatOverlay`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LiveChatOverlayProps {
    /// Each message's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The messages, oldest first.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// Bar or card box.
    #[prop(default)]
    pub variant: Prop<LiveChatOverlayVariant>,
}

/// The looks of [`LiveChatOverlay`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LiveChatOverlayVariant {
    /// A bar.
    #[default]
    Bar,
    /// A card.
    Card,
}

/// What a [`LiveChatOverlay`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LiveChatOverlayEvent {
    /// The host sent a message.
    #[args(text)]
    Send(String),
    /// Slow mode was switched.
    #[args(on)]
    Slow(bool),
}

/// the chat over the stream: the latest messages with their author, a chip for slow mode, and the box to write as the host.
#[component]
pub fn LiveChatOverlay(props: LiveChatOverlayProps, cx: Scope<LiveChatOverlayEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let lines = dynamic(move || { let n = props.messages.with(|m| m.len()); stack().variant(StackVariant::Column).children(props.messages.get().into_iter().enumerate().skip(n.saturating_sub(6)).map(move |(i, m)| message_bubble().text(m).author(props.authors.with(|a| a.get(i).cloned().unwrap_or_default())).variant(MessageBubbleVariant::Incoming).size(Size::Small).into_element()).collect::<Vec<_>>()) });
            stack().variant(StackVariant::Column)
                .child(
                    lines
                )
                .child(
                    toggle_chip().label(copy::LC_SLOW()).variant(ToggleChipVariant::Ink).size(Size::Small).on_change(move |v: &bool| cx.emit(LiveChatOverlayEvent::Slow(*v)))
                )
                .child(
                    composer().label(copy::LC_BOX()).placeholder(copy::LC_PLACEHOLDER()).max(200).labels(split(copy::LC_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { LiveChatOverlayVariant::Bar => ComposerVariant::Bar, LiveChatOverlayVariant::Card => ComposerVariant::Card }))
                        .on_send(move |t: &String| cx.emit(LiveChatOverlayEvent::Send(t.clone())))
                )
        })
    })
}
