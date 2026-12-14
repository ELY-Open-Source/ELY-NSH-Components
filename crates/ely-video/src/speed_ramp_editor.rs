//! 1396 SpeedRampEditor: a clip's speed over its length as a curve to shape, the new length, and chips for frame blending and keeping the pitch. (compose dd463052)

use ely_nsh_base::{CurveEditorVariant, MonoReadoutVariant, Size, StackVariant, ToggleChipVariant, curve_editor, mono_readout, stack, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SpeedRampEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SpeedRampEditorProps {
    /// The speed curve as x, y pairs from 0 to 1; y 0.5 is normal speed.
    #[prop(default)]
    pub points: Prop<Vec<f64>>,
    /// The clip length at normal speed.
    #[prop(default)]
    pub seconds: Prop<f64>,
    /// A grid or dot plot.
    #[prop(default)]
    pub variant: Prop<SpeedRampEditorVariant>,
}

/// The looks of [`SpeedRampEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpeedRampEditorVariant {
    /// A grid plot.
    #[default]
    Grid,
    /// A dot plot.
    Dots,
}

/// What a [`SpeedRampEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SpeedRampEditorEvent {
    /// The curve changed.
    #[args(points)]
    Change(Vec<f64>),
    /// Frame blending was switched.
    #[args(on)]
    Blend(bool),
    /// Keeping the pitch was switched.
    #[args(on)]
    Pitch(bool),
}

/// a clip's speed over its length as a curve to shape, the new length, and chips for frame blending and keeping the pitch.
#[component]
pub fn SpeedRampEditor(props: SpeedRampEditorProps, cx: Scope<SpeedRampEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let curve = signal(props.points.get_untracked());
            effect(move || curve.set(props.points.get()));
            let length = move || { let p = curve.get(); let n = (p.len() / 2).max(1); let mean = (0..n).map(|i| p.get(i * 2 + 1).copied().unwrap_or(0.5) * 2.0).sum::<f64>() / n as f64; SharedString::from(format!("{:.1}", props.seconds.get() / mean.max(0.05))) };
            stack().variant(StackVariant::Column)
                .child(
                    curve_editor().label(copy::SR_CURVE()).points(Prop::bind(move || curve.get())).presets(split(copy::SR_PRESETS())).labels(split(copy::SR_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { SpeedRampEditorVariant::Grid => CurveEditorVariant::Grid, SpeedRampEditorVariant::Dots => CurveEditorVariant::Dots }))
                        .on_change(move |v: &Vec<f64>| { curve.set(v.clone()); cx.emit(SpeedRampEditorEvent::Change(v.clone())) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::SR_LENGTH()).value(Prop::bind(length)).unit(copy::SR_UNIT()).places(6).variant(MonoReadoutVariant::Frame).size(Size::Small)
                        )
                        .child(
                            toggle_chip().label(copy::SR_BLEND()).variant(ToggleChipVariant::Ink).size(Size::Small).on_change(move |v: &bool| cx.emit(SpeedRampEditorEvent::Blend(*v)))
                        )
                        .child(
                            toggle_chip().label(copy::SR_PITCH()).variant(ToggleChipVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(SpeedRampEditorEvent::Pitch(*v)))
                        )
                )
        })
    })
}
