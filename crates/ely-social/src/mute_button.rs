//! 1923 MuteButton: the microphone key: it crosses the mic out when muted, and while open a row of lamps shows your voice level. (compose 514165b9)

use ely_nsh_base::{CaptionVariant, IconButtonVariant, IconGlyph, LedBarVariant, Size, StackVariant, caption, icon_button, led_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MuteButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MuteButtonProps {
    /// The microphone is muted.
    #[prop(default)]
    pub muted: Prop<bool>,
    /// Your voice level, 0 to 1.
    #[prop(default)]
    pub level: Prop<f32>,
    /// An outline or primary key.
    #[prop(default)]
    pub variant: Prop<MuteButtonVariant>,
    /// The key side.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`MuteButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MuteButtonVariant {
    /// An outline key.
    #[default]
    Outline,
    /// A primary key.
    Primary,
}

/// What a [`MuteButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MuteButtonEvent {
    /// The mute changed.
    #[args(muted)]
    Change(bool),
}

/// the microphone key: it crosses the mic out when muted, and while open a row of lamps shows your voice level.
#[component]
pub fn MuteButton(props: MuteButtonProps, cx: Scope<MuteButtonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let muted = signal(props.muted.get_untracked());
            effect(move || muted.set(props.muted.get()));
            stack().variant(StackVariant::Column)
                .child(
                    icon_button().size(props.size)
                        .glyph(Prop::bind(move || if muted.get() { IconGlyph::MicOff } else { IconGlyph::Mic }))
                        .label(Prop::bind(move || SharedString::from(if muted.get() { copy::MU_UNMUTE() } else { copy::MU_MUTE() })))
                        .variant(Prop::bind(move || match props.variant.get() { MuteButtonVariant::Outline => IconButtonVariant::Outline, MuteButtonVariant::Primary => IconButtonVariant::Primary }))
                        .on_press(move || { muted.update(|m| *m = !*m); cx.emit(MuteButtonEvent::Change(muted.get_untracked())) })
                )
                .child(
                    led_bar().label(copy::MU_LEVEL()).readout(copy::MU_READ()).segments(8u32).variant(LedBarVariant::Dot).size(Size::Small)
                        .value(Prop::bind(move || if muted.get() { 0.0 } else { props.level.get() }))
                )
                .child(
                    caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(if muted.get() { copy::MU_IS_MUTED() } else { copy::MU_IS_OPEN() })))
                )
        })
    })
}
