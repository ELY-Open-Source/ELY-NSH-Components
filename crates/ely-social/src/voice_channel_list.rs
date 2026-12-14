//! 1916 VoiceChannelList: a server's voice rooms: each with who is in it, a lamp on the one you are in, and join and leave keys. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, HeadingVariant, LedIndicatorVariant, PresenceAvatarsVariant, Size, StackVariant, button, heading, led_indicator, presence_avatars, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VoiceChannelList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VoiceChannelListProps {
    /// The voice rooms.
    #[prop(default)]
    pub rooms: Prop<Vec<SharedString>>,
    /// Who is in a room.
    #[prop(default)]
    pub people: Prop<Vec<SharedString>>,
    /// Each person's room, an index in `rooms`.
    #[prop(default)]
    pub places: Prop<Vec<u32>>,
    /// The room you are in; past the end is none.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Stacked or roster avatars.
    #[prop(default)]
    pub variant: Prop<VoiceChannelListVariant>,
}

/// The looks of [`VoiceChannelList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VoiceChannelListVariant {
    /// Stacked avatars.
    #[default]
    Stack,
    /// A roster.
    Roster,
}

/// What a [`VoiceChannelList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VoiceChannelListEvent {
    /// A room was joined.
    #[args(room)]
    Join(u32),
    /// The room was left.
    Leave,
}

/// a server's voice rooms: each with who is in it, a lamp on the one you are in, and join and leave keys.
#[component]
pub fn VoiceChannelList(props: VoiceChannelListProps, cx: Scope<VoiceChannelListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rooms = dynamic(move || stack().variant(StackVariant::Column).children(props.rooms.get().into_iter().enumerate().map(move |(i, r)| { let i = i as u32;
              let inside = props.people.with(|p| p.iter().enumerate().filter(|(k, _)| props.places.with(|pl| pl.get(*k).copied()) == Some(i)).map(|(_, n)| n.clone()).collect::<Vec<_>>());
              let here = props.current.get() == i;
              stack().variant(StackVariant::Column)
                .child(stack().variant(StackVariant::Row)
                  .child(led_indicator().label(r.clone()).lit(here).on(copy::VC_IN()).off(copy::VC_OUT()).variant(LedIndicatorVariant::Signal).size(Size::Small))
                  .child(if here { button().label(copy::VC_LEAVE()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(VoiceChannelListEvent::Leave)) } else { button().label(copy::VC_JOIN()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(VoiceChannelListEvent::Join(i))) }))
                .child(presence_avatars().label(r).statuses(vec![0; inside.len()]).names(inside).labels(split(copy::VC_WORDS())).max(6u32).size(Size::Small)
                  .variant(match props.variant.get() { VoiceChannelListVariant::Stack => PresenceAvatarsVariant::Stack, VoiceChannelListVariant::Roster => PresenceAvatarsVariant::Roster })) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::VC_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    rooms
                )
        })
    })
}
