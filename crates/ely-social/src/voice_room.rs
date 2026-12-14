//! 1932 VoiceRoom: a live audio room: its topic, the speakers on stage with their status, the listeners counted, and raise-hand and leave keys. (compose 514165b9)

use ely_nsh_base::{BadgeVariant, ButtonVariant, CounterVariant, HeadingVariant, PresenceAvatarsVariant, Size, StackVariant, ToggleButtonVariant, badge, button, counter, heading, presence_avatars, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VoiceRoom`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VoiceRoomProps {
    /// What the room is about.
    #[prop(default)]
    pub topic: Prop<SharedString>,
    /// Who is on stage.
    #[prop(default)]
    pub speakers: Prop<Vec<SharedString>>,
    /// Each speaker's status: 0 speaking, 1 away, 2 muted, 3 offline.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// How many are listening.
    #[prop(default)]
    pub listeners: Prop<u32>,
    /// A stage roster or stack.
    #[prop(default)]
    pub variant: Prop<VoiceRoomVariant>,
}

/// The looks of [`VoiceRoom`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VoiceRoomVariant {
    /// A roster.
    #[default]
    Roster,
    /// A stack.
    Stack,
}

/// What a [`VoiceRoom`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VoiceRoomEvent {
    /// The hand was raised or lowered.
    #[args(raised)]
    Raise(bool),
    /// The room was left.
    Leave,
}

/// a live audio room: its topic, the speakers on stage with their status, the listeners counted, and raise-hand and leave keys.
#[component]
pub fn VoiceRoom(props: VoiceRoomProps, cx: Scope<VoiceRoomEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let raised = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    badge().label(copy::VR_LIVE()).variant(BadgeVariant::Live).size(Size::Small)
                )
                .child(
                    heading().text(props.topic).variant(HeadingVariant::Title)
                )
                .child(
                    presence_avatars().label(copy::VR_STAGE()).names(props.speakers).statuses(props.statuses).labels(split(copy::VR_WORDS())).max(8u32).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { VoiceRoomVariant::Roster => PresenceAvatarsVariant::Roster, VoiceRoomVariant::Stack => PresenceAvatarsVariant::Stack }))
                )
                .child(
                    counter().label(copy::VR_LISTENING()).value(props.listeners).places(5u32).variant(CounterVariant::Ink).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            toggle_button().pressed(raised).variant(ToggleButtonVariant::Accent)
                                .label(Prop::bind(move || SharedString::from(if raised.get() { copy::VR_LOWER() } else { copy::VR_RAISE() })))
                                .on_change(move |v: &bool| { raised.set(*v); cx.emit(VoiceRoomEvent::Raise(*v)) })
                        )
                        .child(
                            button().label(copy::VR_LEAVE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(VoiceRoomEvent::Leave))
                        )
                )
        })
    })
}
