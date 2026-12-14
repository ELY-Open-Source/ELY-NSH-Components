//! 1919 IncomingCall: a call coming in: the caller's avatar set large, their name, voice or video, a ringing mark, and decline, reply-by-message and accept keys. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, CaptionVariant, HeadingVariant, IconButtonVariant, IconGlyph, Size, SpinnerVariant, StackVariant, avatar, caption, heading, icon_button, spinner, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IncomingCall`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IncomingCallProps {
    /// Who is calling.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Their photo; empty shows initials.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// 0 a voice call, 1 a video call.
    #[prop(default)]
    pub kind: Prop<u32>,
    /// A round or square avatar.
    #[prop(default)]
    pub variant: Prop<IncomingCallVariant>,
}

/// The looks of [`IncomingCall`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IncomingCallVariant {
    /// A round avatar.
    #[default]
    Round,
    /// A square avatar.
    Square,
}

/// What a [`IncomingCall`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IncomingCallEvent {
    /// The call was accepted.
    Accept,
    /// The call was declined.
    Decline,
    /// A message was sent instead.
    Message,
}

/// a call coming in: the caller's avatar set large, their name, voice or video, a ringing mark, and decline, reply-by-message and accept keys.
#[component]
pub fn IncomingCall(props: IncomingCallProps, cx: Scope<IncomingCallEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    avatar().name(props.name).src(props.src).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { IncomingCallVariant::Round => AvatarVariant::Round, IncomingCallVariant::Square => AvatarVariant::Square }))
                )
                .child(
                    heading().text(props.name).variant(HeadingVariant::Display)
                )
                .child(
                    caption().variant(CaptionVariant::Figure).text(Prop::bind(move || SharedString::from(if props.kind.get() == 1 { copy::IC_VIDEO() } else { copy::IC_VOICE() })))
                )
                .child(
                    spinner().label(copy::IC_RINGING()).variant(SpinnerVariant::Dots)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            icon_button().glyph(IconGlyph::Hangup).label(copy::IC_DECLINE()).variant(IconButtonVariant::Accent).size(Size::Large).on_press(move || cx.emit(IncomingCallEvent::Decline))
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Chat).label(copy::IC_MESSAGE()).variant(IconButtonVariant::Quiet).on_press(move || cx.emit(IncomingCallEvent::Message))
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Mic).label(copy::IC_ACCEPT()).variant(IconButtonVariant::Primary).size(Size::Large).on_press(move || cx.emit(IncomingCallEvent::Accept))
                        )
                )
        })
    })
}
