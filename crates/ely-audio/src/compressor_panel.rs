//! 1352 CompressorPanel: a compressor: the in to out curve with its knee, threshold and ratio knobs, attack and release on a double knob, and the gain it takes off. (compose 39f40aa2)

use ely_nsh_base::{CurveEditorVariant, DualKnobEvent, LedBarVariant, Size, StackVariant, curve_editor, dual_knob, knob, led_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CompressorPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CompressorPanelProps {
    /// The transfer curve as x, y pairs, 0 to 1.
    #[prop(default)]
    pub points: Prop<Vec<f64>>,
    /// The threshold in dB, -60 to 0.
    #[prop(default)]
    pub threshold: Prop<f32>,
    /// The ratio, 1 to 20.
    #[prop(default)]
    pub ratio: Prop<f32>,
    /// Attack and release, 0 to 1 of their range.
    #[prop(default)]
    pub times: Prop<Vec<f32>>,
    /// The gain taken off, 0 to 1 of 24 dB.
    #[prop(default)]
    pub reduction: Prop<f32>,
    /// Grid or dot plot.
    #[prop(default)]
    pub variant: Prop<CompressorPanelVariant>,
}

/// The looks of [`CompressorPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CompressorPanelVariant {
    /// A grid plot.
    #[default]
    Grid,
    /// A dot plot.
    Dots,
}

/// What a [`CompressorPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CompressorPanelEvent {
    /// The curve was drawn.
    #[args(points)]
    Curve(Vec<f64>),
    /// A knob moved: 0 threshold, 1 ratio, 2 attack, 3 release.
    #[args(control, value)]
    Change(u32, f32),
}

/// a compressor: the in to out curve with its knee, threshold and ratio knobs, attack and release on a double knob, and the gain it takes off.
#[component]
pub fn CompressorPanel(props: CompressorPanelProps, cx: Scope<CompressorPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let time = move |i: usize| props.times.with(|t| t.get(i).copied().unwrap_or(0.0));
            stack().variant(StackVariant::Column)
                .child(
                    curve_editor().label(copy::CP_CURVE()).points(props.points).presets(split(copy::CP_PRESETS())).labels(split(copy::CP_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { CompressorPanelVariant::Grid => CurveEditorVariant::Grid, CompressorPanelVariant::Dots => CurveEditorVariant::Dots }))
                        .on_change(move |p: &Vec<f64>| cx.emit(CompressorPanelEvent::Curve(p.clone())))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            knob().label(copy::CP_THRESHOLD()).value(props.threshold).min(-60.0).max(0.0).step(0.5).size(Size::Small).on_change(move |v: &f32| cx.emit(CompressorPanelEvent::Change(0, *v)))
                        )
                        .child(
                            knob().label(copy::CP_RATIO()).value(props.ratio).min(1.0).max(20.0).step(0.1).size(Size::Small).on_change(move |v: &f32| cx.emit(CompressorPanelEvent::Change(1, *v)))
                        )
                        .child(
                            dual_knob().labels(split(copy::CP_TIMES())).outer(Prop::bind(move || time(0))).inner(Prop::bind(move || time(1))).size(Size::Small)
                                .on_change(move |e: &DualKnobEvent| { let DualKnobEvent::Change(k, v) = e; cx.emit(CompressorPanelEvent::Change(2 + *k, *v)) })
                        )
                )
                .child(
                    led_bar().label(copy::CP_GR()).value(props.reduction).readout(copy::CP_GR_READOUT()).segments(12).variant(LedBarVariant::Block).size(Size::Small)
                )
        })
    })
}
