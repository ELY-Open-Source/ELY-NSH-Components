//! 1928 ActiveSpeakerHighlight: the tile of whoever speaks: a frame tagged speaking that closes round their avatar, their name, and their voice level on a lamp bar. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, FrameVariant, LedBarVariant, Size, StackVariant, avatar, frame, label, led_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ActiveSpeakerHighlight`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ActiveSpeakerHighlightProps {
    /// Who it is.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Their photo; empty shows initials.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Their voice level, 0 to 1.
    #[prop(default)]
    pub level: Prop<f32>,
    /// They are speaking now.
    #[prop(default)]
    pub live: Prop<bool>,
    /// A bracket or ruler frame.
    #[prop(default)]
    pub variant: Prop<ActiveSpeakerHighlightVariant>,
}

/// The looks of [`ActiveSpeakerHighlight`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ActiveSpeakerHighlightVariant {
    /// A bracket frame.
    #[default]
    Bracket,
    /// A ruler frame.
    Ruler,
}

/// the tile of whoever speaks: a frame tagged speaking that closes round their avatar, their name, and their voice level on a lamp bar.
#[component]
pub fn ActiveSpeakerHighlight(props: ActiveSpeakerHighlightProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            frame()
                .tag(Prop::bind(move || SharedString::from(if props.live.get() { copy::AS_SPEAKING() } else { copy::AS_QUIET() })))
                .variant(Prop::bind(move || match props.variant.get() { ActiveSpeakerHighlightVariant::Bracket => FrameVariant::Bracket, ActiveSpeakerHighlightVariant::Ruler => FrameVariant::Ruler }))
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            avatar().name(props.name).src(props.src).variant(AvatarVariant::Square).size(Size::Large)
                        )
                        .child(
                            label().text(props.name)
                        )
                        .child(
                            led_bar().label(copy::AS_LEVEL()).readout(copy::AS_READ()).segments(10u32).variant(LedBarVariant::Block).size(Size::Small)
                                .value(Prop::bind(move || if props.live.get() { props.level.get() } else { 0.0 }))
                        )
                )
        })
    })
}
