//! 1930 CallParticipants: who is in a call: each person with their microphone state and a mute key, then mute-all and invite keys for the host. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, ButtonVariant, IconGlyph, IconVariant, PanelVariant, Size, StackVariant, TextVariant, avatar, button, icon, panel, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CallParticipants`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CallParticipantsProps {
    /// The people in the call.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The indexes of the muted people.
    #[prop(default)]
    pub muted: Prop<Vec<u32>>,
    /// Round or square avatars.
    #[prop(default)]
    pub variant: Prop<CallParticipantsVariant>,
}

/// The looks of [`CallParticipants`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CallParticipantsVariant {
    /// Round avatars.
    #[default]
    Round,
    /// Square avatars.
    Square,
}

/// What a [`CallParticipants`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CallParticipantsEvent {
    /// A person was muted.
    #[args(person)]
    Mute(u32),
    /// Everyone was muted.
    MuteAll,
    /// The invite key was pressed.
    Invite,
}

/// who is in a call: each person with their microphone state and a mute key, then mute-all and invite keys for the host.
#[component]
pub fn CallParticipants(props: CallParticipantsProps, cx: Scope<CallParticipantsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.names.get().into_iter().enumerate().map(move |(i, n)| { let i = i as u32;
              let off = props.muted.with(|m| m.contains(&i));
              stack().variant(StackVariant::Row)
                .child(avatar().name(n.clone()).size(Size::Small).variant(match props.variant.get() { CallParticipantsVariant::Round => AvatarVariant::Round, CallParticipantsVariant::Square => AvatarVariant::Square }))
                .child(text().text(n).variant(TextVariant::Body))
                .child(icon().glyph(if off { IconGlyph::MicOff } else { IconGlyph::Mic }).label(SharedString::from(if off { copy::CP_MUTED() } else { copy::CP_OPEN() })).variant(IconVariant::Muted).size(Size::Small))
                .child(button().label(copy::CP_MUTE()).variant(ButtonVariant::Quiet).size(Size::Small).disabled(off).on_press(move || cx.emit(CallParticipantsEvent::Mute(i)))) })).into_element());
            panel().variant(PanelVariant::Ruled)
                .title(Prop::bind(move || SharedString::from(copy::CP_TITLE().replace("{n}", &props.names.with(|n| n.len()).to_string()))))
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            rows
                        )
                        .child(
                            stack().variant(StackVariant::Row)
                                .child(
                                    button().label(copy::CP_MUTE_ALL()).variant(ButtonVariant::Outline).on_press(move || cx.emit(CallParticipantsEvent::MuteAll))
                                )
                                .child(
                                    button().label(copy::CP_INVITE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(CallParticipantsEvent::Invite))
                                )
                        )
                )
        })
    })
}
