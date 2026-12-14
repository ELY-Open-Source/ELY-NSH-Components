//! 1316 LfoSection: a low-frequency oscillator: its shape on a small screen with rate, depth and sync, the setting it moves, and retrigger on each note. (compose 39f40aa2)

use ely_nsh_base::{LfoShapeVariant, Size, StackVariant, ToggleButtonVariant, endless_encoder, lfo_shape, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LfoSection`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LfoSectionProps {
    /// The shapes: sine, triangle, saw, square, sample and hold.
    #[prop(default)]
    pub shapes: Prop<Vec<SharedString>>,
    /// The shape in use.
    #[prop(default)]
    pub shape: Prop<u32>,
    /// The rate in hertz, 0.1 to 20, and the depth, 0 to 1.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// The settings it can move.
    #[prop(default)]
    pub targets: Prop<Vec<SharedString>>,
    /// The setting it moves.
    #[prop(default)]
    pub target: Prop<u32>,
    /// Inverse or outline screen.
    #[prop(default)]
    pub variant: Prop<LfoSectionVariant>,
}

/// The looks of [`LfoSection`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LfoSectionVariant {
    /// An inverse screen.
    #[default]
    Inverse,
    /// An outlined screen.
    Outline,
}

/// What a [`LfoSection`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LfoSectionEvent {
    /// Another shape was chosen.
    #[args(shape)]
    Shape(u32),
    /// The rate moved.
    #[args(hz)]
    Rate(f32),
    /// The depth moved.
    #[args(depth)]
    Depth(f32),
    /// Another setting is moved.
    #[args(setting)]
    Target(u32),
    /// Retrigger was switched.
    #[args(on)]
    Retrigger(bool),
}

/// a low-frequency oscillator: its shape on a small screen with rate, depth and sync, the setting it moves, and retrigger on each note.
#[component]
pub fn LfoSection(props: LfoSectionProps, cx: Scope<LfoSectionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    lfo_shape().label(copy::LF_SHAPE()).shapes(props.shapes).value(props.shape).values(props.values).labels(split(copy::LF_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { LfoSectionVariant::Inverse => LfoShapeVariant::Inverse, LfoSectionVariant::Outline => LfoShapeVariant::Outline }))
                        .on_shape(move |i: &u32| cx.emit(LfoSectionEvent::Shape(*i)))
                        .on_rate(move |v: &f32| cx.emit(LfoSectionEvent::Rate(*v)))
                        .on_depth(move |v: &f32| cx.emit(LfoSectionEvent::Depth(*v)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            endless_encoder().label(copy::LF_TARGET()).items(props.targets).value(props.target).readout(copy::LF_TARGET_READOUT()).size(Size::Small).on_change(move |i: &u32| cx.emit(LfoSectionEvent::Target(*i)))
                        )
                        .child(
                            toggle_button().label(copy::LF_RETRIGGER()).variant(ToggleButtonVariant::Ink).size(Size::Small).on_change(move |v: &bool| cx.emit(LfoSectionEvent::Retrigger(*v)))
                        )
                )
        })
    })
}
