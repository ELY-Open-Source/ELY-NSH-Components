//! 1423 BlurPanel: the blur: its kind, knobs for the radius and angle, and a chip to repeat the edges. (compose dd463052)

use ely_nsh_base::{KnobVariant, Size, StackVariant, ToggleChipVariant, knob, segmented_control, stack, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BlurPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BlurPanelProps {
    /// The radius in pixels.
    #[prop(default)]
    pub radius: Prop<f32>,
    /// The angle in degrees, for a directional blur.
    #[prop(default)]
    pub angle: Prop<f32>,
    /// Outline or inverse knobs.
    #[prop(default)]
    pub variant: Prop<BlurPanelVariant>,
}

/// The looks of [`BlurPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BlurPanelVariant {
    /// Outline knobs.
    #[default]
    Outline,
    /// Inverse knobs.
    Inverse,
}

/// What a [`BlurPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BlurPanelEvent {
    /// The kind changed: 0 gaussian, 1 box, 2 lens, 3 directional.
    #[args(kind)]
    Kind(u32),
    /// The radius moved.
    #[args(pixels)]
    Radius(f32),
    /// The angle moved.
    #[args(degrees)]
    Angle(f32),
    /// Repeating the edges was switched.
    #[args(on)]
    Edges(bool),
}

/// the blur: its kind, knobs for the radius and angle, and a chip to repeat the edges.
#[component]
pub fn BlurPanel(props: BlurPanelProps, cx: Scope<BlurPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let kind = signal(0u32);
            let look = move || match props.variant.get() { BlurPanelVariant::Outline => KnobVariant::Outline, BlurPanelVariant::Inverse => KnobVariant::Inverse };
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::BP_KIND()).items(split(copy::BP_KINDS())).value(Prop::bind(move || kind.get())).size(Size::Small).on_change(move |i: &u32| { kind.set(*i); cx.emit(BlurPanelEvent::Kind(*i)) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            knob().label(copy::BP_RADIUS()).value(props.radius).min(0.0).max(250.0).step(0.5).variant(Prop::bind(look)).on_change(move |v: &f32| cx.emit(BlurPanelEvent::Radius(*v)))
                        )
                        .child(
                            knob().label(copy::BP_ANGLE()).value(props.angle).min(0.0).max(360.0).step(1.0).variant(Prop::bind(look)).disabled(Prop::bind(move || kind.get() != 3)).on_change(move |v: &f32| cx.emit(BlurPanelEvent::Angle(*v)))
                        )
                )
                .child(
                    toggle_chip().label(copy::BP_EDGES()).variant(ToggleChipVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(BlurPanelEvent::Edges(*v)))
                )
        })
    })
}
