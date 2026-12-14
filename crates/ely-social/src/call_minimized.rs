//! 1937 CallMinimized: a call shrunk to a floating window: the other side's picture or avatar, the time, and mute, expand and end keys. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, CodeVariant, IconButtonVariant, IconGlyph, Size, StackVariant, ThumbnailVariant, avatar, code, icon_button, stack, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CallMinimized`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CallMinimizedProps {
    /// Who the call is with.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Their picture; empty shows their avatar.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// How long the call has run.
    #[prop(default)]
    pub seconds: Prop<u32>,
    /// Floating or outline keys.
    #[prop(default)]
    pub variant: Prop<CallMinimizedVariant>,
}

/// The looks of [`CallMinimized`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CallMinimizedVariant {
    /// Floating keys.
    #[default]
    Floating,
    /// Outline keys.
    Outline,
}

/// What a [`CallMinimized`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CallMinimizedEvent {
    /// The microphone was muted or opened.
    #[args(muted)]
    Mute(bool),
    /// The call was brought back full size.
    Expand,
    /// The call was ended.
    End,
}

/// a call shrunk to a floating window: the other side's picture or avatar, the time, and mute, expand and end keys.
#[component]
pub fn CallMinimized(props: CallMinimizedProps, cx: Scope<CallMinimizedEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let muted = signal(false);
            let look = move || match props.variant.get() { CallMinimizedVariant::Floating => IconButtonVariant::Floating, CallMinimizedVariant::Outline => IconButtonVariant::Outline };
            let face = dynamic(move || if props.src.with(|s| s.is_empty()) { avatar().name(props.name.get()).variant(AvatarVariant::Ink).size(Size::Large).into_element() } else { thumbnail().src(props.src.get()).label(props.name.get()).announce(SharedString::from(copy::CX_RETURN().replace("{name}", &props.name.get()))).variant(ThumbnailVariant::Frame)
              .on_press(move || cx.emit(CallMinimizedEvent::Expand)).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    face
                )
                .child(
                    code().variant(CodeVariant::Ink).text(Prop::bind(move || { let s = props.seconds.get(); SharedString::from(format!("{:02}:{:02}", s / 60, s % 60)) }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            icon_button().size(Size::Small).variant(Prop::bind(look))
                                .glyph(Prop::bind(move || if muted.get() { IconGlyph::MicOff } else { IconGlyph::Mic }))
                                .label(Prop::bind(move || SharedString::from(if muted.get() { copy::CX_UNMUTE() } else { copy::CX_MUTE() })))
                                .on_press(move || { muted.update(|m| *m = !*m); cx.emit(CallMinimizedEvent::Mute(muted.get_untracked())) })
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Maximize).label(copy::CX_EXPAND()).size(Size::Small).variant(Prop::bind(look)).on_press(move || cx.emit(CallMinimizedEvent::Expand))
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Hangup).label(copy::CX_END()).variant(IconButtonVariant::Accent).size(Size::Small).on_press(move || cx.emit(CallMinimizedEvent::End))
                        )
                )
        })
    })
}
