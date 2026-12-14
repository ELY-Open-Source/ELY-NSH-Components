//! 2008 LiveAudioRoom: a live talk room: its topic with a live badge, the speakers with their status, the listeners stacked with a count, a raise-hand key and a leave key. (compose 91068e5b)

use ely_nsh_base::{AvatarGroupVariant, BadgeVariant, ButtonVariant, HeadingVariant, PresenceAvatarsVariant, Size, StackVariant, ToggleButtonVariant, avatar_group, badge, button, heading, presence_avatars, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LiveAudioRoom`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LiveAudioRoomProps {
    /// What the room is about.
    #[prop(default)]
    pub topic: Prop<SharedString>,
    /// Who is on stage.
    #[prop(default)]
    pub speakers: Prop<Vec<SharedString>>,
    /// Each speaker's status: 0 speaking, 1 away, 2 muted, 3 gone.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// Who is listening.
    #[prop(default)]
    pub listeners: Prop<Vec<SharedString>>,
    /// A roster or a stack.
    #[prop(default)]
    pub variant: Prop<LiveAudioRoomVariant>,
}

/// The looks of [`LiveAudioRoom`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LiveAudioRoomVariant {
    /// A roster.
    #[default]
    Roster,
    /// A stack.
    Stack,
}

/// What a [`LiveAudioRoom`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LiveAudioRoomEvent {
    /// The hand was raised or lowered.
    #[args(raised)]
    Hand(bool),
    /// The room was left.
    Leave,
}

/// a live talk room: its topic with a live badge, the speakers with their status, the listeners stacked with a count, a raise-hand key and a leave key.
#[component]
pub fn LiveAudioRoom(props: LiveAudioRoomProps, cx: Scope<LiveAudioRoomEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let hand = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            badge().label(copy::LR_LIVE()).announce(copy::LR_LIVE()).variant(BadgeVariant::Live).size(Size::Small)
                        )
                        .child(
                            heading().text(props.topic).variant(HeadingVariant::Section)
                        )
                )
                .child(
                    presence_avatars().label(copy::LR_STAGE()).names(props.speakers).statuses(props.statuses).labels(split(copy::LR_STAGE_WORDS())).max(6u32)
                        .variant(Prop::bind(move || match props.variant.get() { LiveAudioRoomVariant::Roster => PresenceAvatarsVariant::Roster, LiveAudioRoomVariant::Stack => PresenceAvatarsVariant::Stack }))
                )
                .child(
                    avatar_group().names(props.listeners).label(copy::LR_LISTENERS()).max(5u32).overflow(copy::LR_OVERFLOW()).more(copy::LR_MORE()).variant(AvatarGroupVariant::Stack).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            toggle_button().label(copy::LR_HAND()).pressed(Prop::bind(move || hand.get())).variant(ToggleButtonVariant::Accent).size(Size::Small)
                                .on_change(move |v: &bool| { hand.set(*v); cx.emit(LiveAudioRoomEvent::Hand(*v)) })
                        )
                        .child(
                            button().label(copy::LR_LEAVE()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(LiveAudioRoomEvent::Leave))
                        )
                )
        })
    })
}
