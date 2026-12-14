//! 1665 CallScreen: a call in the car: who it is with, how long it has run, and the call keys with the red end key. (compose eaaaed5c)

use ely_nsh_base::{AvatarVariant, CallControlsVariant, HeadingVariant, MonoReadoutVariant, Size, StackVariant, TextVariant, avatar, call_controls, heading, mono_readout, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CallScreen`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CallScreenProps {
    /// Who the call is with.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Their number.
    #[prop(default)]
    pub number: Prop<SharedString>,
    /// How long the call has run.
    #[prop(default)]
    pub duration: Prop<SharedString>,
    /// Docked or floating keys.
    #[prop(default)]
    pub variant: Prop<CallScreenVariant>,
}

/// The looks of [`CallScreen`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CallScreenVariant {
    /// Docked keys.
    #[default]
    Dock,
    /// Floating keys.
    Floating,
}

/// What a [`CallScreen`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CallScreenEvent {
    /// Mute was pressed.
    #[args(muted)]
    Mute(bool),
    /// End was pressed.
    End,
}

/// a call in the car: who it is with, how long it has run, and the call keys with the red end key.
#[component]
pub fn CallScreen(props: CallScreenProps, cx: Scope<CallScreenEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    avatar().name(props.name).variant(AvatarVariant::Round).size(Size::Large)
                )
                .child(
                    heading().text(props.name).variant(HeadingVariant::Title)
                )
                .child(
                    text().text(props.number).variant(TextVariant::Muted)
                )
                .child(
                    mono_readout().label(copy::CS_TIME()).value(props.duration).places(5).variant(MonoReadoutVariant::Frame).size(Size::Small)
                )
                .child(
                    call_controls().label(copy::CS_LABEL()).labels(split(copy::CS_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { CallScreenVariant::Dock => CallControlsVariant::Dock, CallScreenVariant::Floating => CallControlsVariant::Floating }))
                        .on_mute(move |m: &bool| cx.emit(CallScreenEvent::Mute(*m)))
                        .on_end(move || cx.emit(CallScreenEvent::End))
                )
        })
    })
}
