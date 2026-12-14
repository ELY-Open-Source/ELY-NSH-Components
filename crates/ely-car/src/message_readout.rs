//! 1667 MessageReadout: a message read out while driving: who sent it and what it says, and quick replies to send without typing. (compose eaaaed5c)

use ely_nsh_base::{ButtonGroupVariant, ButtonVariant, MessageBubbleVariant, Size, StackVariant, button, button_group, message_bubble, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MessageReadout`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MessageReadoutProps {
    /// The message.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// Who sent it.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// When it came.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// Outline or primary reply keys.
    #[prop(default)]
    pub variant: Prop<MessageReadoutVariant>,
}

/// The looks of [`MessageReadout`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MessageReadoutVariant {
    /// Outline keys.
    #[default]
    Outline,
    /// Primary keys.
    Primary,
}

/// What a [`MessageReadout`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MessageReadoutEvent {
    /// A quick reply was pressed.
    #[args(reply)]
    Reply(u32),
    /// Read again was pressed.
    Replay,
}

/// a message read out while driving: who sent it and what it says, and quick replies to send without typing.
#[component]
pub fn MessageReadout(props: MessageReadoutProps, cx: Scope<MessageReadoutEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    message_bubble().text(props.text).author(props.author).time(props.time).statuses(split(copy::MR_STATUSES())).variant(MessageBubbleVariant::Incoming)
                )
                .child(
                    button().label(copy::MR_AGAIN()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(MessageReadoutEvent::Replay))
                )
                .child(
                    button_group().label(copy::MR_REPLIES()).items(split(copy::MR_QUICK()))
                        .variant(Prop::bind(move || match props.variant.get() { MessageReadoutVariant::Outline => ButtonGroupVariant::Outline, MessageReadoutVariant::Primary => ButtonGroupVariant::Primary }))
                        .on_press(move |i: &u32| cx.emit(MessageReadoutEvent::Reply(*i)))
                )
        })
    })
}
