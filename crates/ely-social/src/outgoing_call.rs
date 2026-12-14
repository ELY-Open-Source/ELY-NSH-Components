//! 1920 OutgoingCall: a call going out: who is called, stops for calling, ringing and connected, and the call keys with the red end key. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, CallControlsVariant, HeadingVariant, Size, StackVariant, StepIndicatorVariant, avatar, call_controls, heading, stack, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OutgoingCall`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OutgoingCallProps {
    /// Who is called.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Their photo; empty shows initials.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// 0 calling, 1 ringing, 2 connected.
    #[prop(default)]
    pub stage: Prop<u32>,
    /// Docked or floating keys.
    #[prop(default)]
    pub variant: Prop<OutgoingCallVariant>,
}

/// The looks of [`OutgoingCall`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OutgoingCallVariant {
    /// Docked keys.
    #[default]
    Dock,
    /// Floating keys.
    Floating,
}

/// What a [`OutgoingCall`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OutgoingCallEvent {
    /// The microphone was muted or opened.
    #[args(muted)]
    Mute(bool),
    /// The call was ended.
    End,
}

/// a call going out: who is called, stops for calling, ringing and connected, and the call keys with the red end key.
#[component]
pub fn OutgoingCall(props: OutgoingCallProps, cx: Scope<OutgoingCallEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    avatar().name(props.name).src(props.src).variant(AvatarVariant::Ink).size(Size::Large)
                )
                .child(
                    heading().text(props.name).variant(HeadingVariant::Title)
                )
                .child(
                    step_indicator().items(split(copy::OC_STAGES())).value(props.stage).step_label(copy::OC_STEP()).complete(copy::OC_DONE()).current(copy::OC_NOW()).upcoming(copy::OC_NEXT()).variant(StepIndicatorVariant::Stops)
                )
                .child(
                    call_controls().label(copy::OC_LABEL()).labels(split(copy::OC_KEYS()))
                        .variant(Prop::bind(move || match props.variant.get() { OutgoingCallVariant::Dock => CallControlsVariant::Dock, OutgoingCallVariant::Floating => CallControlsVariant::Floating }))
                        .on_mute(move |v: &bool| cx.emit(OutgoingCallEvent::Mute(*v)))
                        .on_end(move || cx.emit(OutgoingCallEvent::End))
                )
        })
    })
}
