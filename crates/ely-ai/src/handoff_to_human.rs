//! 2564 HandoffToHuman: handing a conversation to a person: why the agent is handing off, who is on hand and their status, your place in the queue, and keys to hand off or stay. (compose 20975926)

use ely_nsh_base::{ButtonVariant, CalloutVariant, CounterVariant, PresenceAvatarsVariant, Size, StackVariant, button, callout, counter, presence_avatars, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HandoffToHuman`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HandoffToHumanProps {
    /// Why it hands off.
    #[prop(default)]
    pub reason: Prop<SharedString>,
    /// Who is on hand.
    #[prop(default)]
    pub people: Prop<Vec<SharedString>>,
    /// Each person's status: 0 online, 1 away, 2 busy, 3 offline.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// Your place in the queue.
    #[prop(default)]
    pub queue: Prop<u32>,
    /// A stack or a roster.
    #[prop(default)]
    pub variant: Prop<HandoffToHumanVariant>,
}

/// The looks of [`HandoffToHuman`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HandoffToHumanVariant {
    /// A stack.
    #[default]
    Stack,
    /// A roster.
    Roster,
}

/// What a [`HandoffToHuman`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HandoffToHumanEvent {
    /// Hand off was pressed.
    Handoff,
    /// Stay was pressed.
    Stay,
}

/// handing a conversation to a person: why the agent is handing off, who is on hand and their status, your place in the queue, and keys to hand off or stay.
#[component]
pub fn HandoffToHuman(props: HandoffToHumanProps, cx: Scope<HandoffToHumanEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    callout().title(copy::HH_TITLE()).body(props.reason).variant(CalloutVariant::Note)
                )
                .child(
                    presence_avatars().label(copy::HH_TEAM()).names(props.people).statuses(props.statuses).labels(split(copy::HH_WORDS())).max(4u32)
                        .variant(Prop::bind(move || match props.variant.get() { HandoffToHumanVariant::Stack => PresenceAvatarsVariant::Stack, HandoffToHumanVariant::Roster => PresenceAvatarsVariant::Roster }))
                )
                .child(
                    counter().label(copy::HH_QUEUE()).value(props.queue).places(2u32).variant(CounterVariant::Ink).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::HH_HANDOFF()).variant(ButtonVariant::Primary).on_press(move || cx.emit(HandoffToHumanEvent::Handoff))
                        )
                        .child(
                            button().label(copy::HH_STAY()).variant(ButtonVariant::Link).on_press(move || cx.emit(HandoffToHumanEvent::Stay))
                        )
                )
        })
    })
}
