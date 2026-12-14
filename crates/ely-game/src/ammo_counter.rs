//! 2074 AmmoCounter: rounds in the magazine on a segment readout, the rounds held in reserve, the magazine as LEDs, and a reload key. (compose d6285785)

use ely_nsh_base::{CaptionVariant, IconButtonVariant, IconGlyph, SegmentDisplayVariant, Size, StackVariant, caption, icon_button, led_bar, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AmmoCounter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AmmoCounterProps {
    /// Rounds in the magazine.
    #[prop(default)]
    pub loaded: Prop<u32>,
    /// What the magazine holds.
    #[prop(default)]
    pub capacity: Prop<u32>,
    /// Rounds held back.
    #[prop(default)]
    pub reserve: Prop<u32>,
    /// LED or LCD digits.
    #[prop(default)]
    pub variant: Prop<AmmoCounterVariant>,
}

/// The looks of [`AmmoCounter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AmmoCounterVariant {
    /// LED digits.
    #[default]
    Led,
    /// LCD digits.
    Lcd,
}

/// What a [`AmmoCounter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AmmoCounterEvent {
    /// The reload key was pressed.
    Reload,
}

/// rounds in the magazine on a segment readout, the rounds held in reserve, the magazine as LEDs, and a reload key.
#[component]
pub fn AmmoCounter(props: AmmoCounterProps, cx: Scope<AmmoCounterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    segment_display().label(copy::AM_LOADED()).value(Prop::bind(move || SharedString::from(props.loaded.get().to_string()))).places(3u32).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { AmmoCounterVariant::Led => SegmentDisplayVariant::Led, AmmoCounterVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            caption().text(Prop::bind(move || SharedString::from(copy::AM_RESERVE().replace("{n}", &props.reserve.get().to_string())))).variant(CaptionVariant::Note)
                        )
                        .child(
                            led_bar().label(copy::AM_MAG()).segments(Prop::bind(move || props.capacity.get().clamp(4, 32)))
                                .value(Prop::bind(move || { let c = props.capacity.get(); if c == 0 { 0.0 } else { props.loaded.get() as f32 / c as f32 } }))
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Turn).label(copy::AM_RELOAD()).variant(IconButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(AmmoCounterEvent::Reload))
                        )
                )
        })
    })
}
