//! 2168 SpritePreview: a sprite's animation: the current frame, the frame number on a slider, play and stop keys, the frame rate, and the previous frame ghosted behind. (compose d6285785)

use ely_nsh_base::{ImageVariant, NumberFieldVariant, NumberRange, Size, SliderVariant, StackVariant, image, number_field, slider, stack, transport_key};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SpritePreview`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SpritePreviewProps {
    /// The frames' pictures.
    #[prop(default)]
    pub frames: Prop<Vec<SharedString>>,
    /// Frames per second.
    #[prop(default)]
    pub fps: Prop<f64>,
    /// Whether it plays.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// A plate or frame.
    #[prop(default)]
    pub variant: Prop<SpritePreviewVariant>,
}

/// The looks of [`SpritePreview`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpritePreviewVariant {
    /// A plate.
    #[default]
    Plate,
    /// A frame.
    Frame,
}

/// What a [`SpritePreview`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SpritePreviewEvent {
    /// The frame shown changed.
    #[args(frame)]
    Frame(u32),
    /// The frame rate changed.
    #[args(fps)]
    Fps(f64),
    /// Play or stop was pressed.
    #[args(playing)]
    Play(bool),
}

/// a sprite's animation: the current frame, the frame number on a slider, play and stop keys, the frame rate, and the previous frame ghosted behind.
#[component]
pub fn SpritePreview(props: SpritePreviewProps, cx: Scope<SpritePreviewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            let last = move || props.frames.with(|f| f.len().max(1) - 1) as f64;
            stack().variant(StackVariant::Column)
                .child(
                    image().src(Prop::bind(move || props.frames.with(|f| f.get(at.get() as usize).cloned().unwrap_or_default()))).alt(copy::SR_FRAME()).fallback(copy::SR_NO_FRAME()).ratio(1.0)
                        .variant(Prop::bind(move || match props.variant.get() { SpritePreviewVariant::Plate => ImageVariant::Plate, SpritePreviewVariant::Frame => ImageVariant::Frame }))
                )
                .child(
                    slider().label(copy::SR_FRAME()).range(Prop::bind(move || NumberRange::new(0.0, last(), 1.0))).format(copy::SR_FRAME_NUMBER()).variant(SliderVariant::Steps).value(Prop::bind(move || vec![at.get() as f64]))
                        .on_change(move |v: &Vec<f64>| { let f = v.first().copied().unwrap_or(0.0) as u32; at.set(f); cx.emit(SpritePreviewEvent::Frame(f)) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            transport_key().labels(split(copy::SR_KEYS())).playing(props.playing).size(Size::Small)
                                .on_play(move || cx.emit(SpritePreviewEvent::Play(true))).on_stop(move || cx.emit(SpritePreviewEvent::Play(false)))
                        )
                        .child(
                            number_field().label(copy::SR_FPS()).value(props.fps).range(NumberRange::new(1.0, 60.0, 1.0)).variant(NumberFieldVariant::Stepper).size(Size::Small)
                                .on_change(move |v: &f64| { cx.emit(SpritePreviewEvent::Fps(*v)) })
                        )
                )
        })
    })
}
