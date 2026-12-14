//! 1407 CurvesPanel: the grade's curves: the channel to shape, its curve, and a key to reset it. (compose dd463052)

use ely_nsh_base::{ButtonVariant, CurveEditorVariant, SegmentedControlVariant, Size, StackVariant, button, curve_editor, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CurvesPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CurvesPanelProps {
    /// The chosen channel's curve as x, y pairs from 0 to 1.
    #[prop(default)]
    pub points: Prop<Vec<f64>>,
    /// A grid or dot plot.
    #[prop(default)]
    pub variant: Prop<CurvesPanelVariant>,
}

/// The looks of [`CurvesPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CurvesPanelVariant {
    /// A grid plot.
    #[default]
    Grid,
    /// A dot plot.
    Dots,
}

/// What a [`CurvesPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CurvesPanelEvent {
    /// Another channel was chosen: 0 luma, 1 red, 2 green, 3 blue.
    #[args(channel)]
    Channel(u32),
    /// The curve changed.
    #[args(points)]
    Change(Vec<f64>),
    /// Reset was pressed.
    Reset,
}

/// the grade's curves: the channel to shape, its curve, and a key to reset it.
#[component]
pub fn CurvesPanel(props: CurvesPanelProps, cx: Scope<CurvesPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let curve = signal(props.points.get_untracked());
            effect(move || curve.set(props.points.get()));
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::CV_CHANNEL()).items(split(copy::CV_CHANNELS())).variant(SegmentedControlVariant::Solid).size(Size::Small).on_change(move |i: &u32| cx.emit(CurvesPanelEvent::Channel(*i)))
                )
                .child(
                    curve_editor().label(copy::CV_CURVE()).points(Prop::bind(move || curve.get())).presets(split(copy::CV_PRESETS())).labels(split(copy::CV_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { CurvesPanelVariant::Grid => CurveEditorVariant::Grid, CurvesPanelVariant::Dots => CurveEditorVariant::Dots }))
                        .on_change(move |v: &Vec<f64>| { curve.set(v.clone()); cx.emit(CurvesPanelEvent::Change(v.clone())) })
                )
                .child(
                    button().label(copy::CV_RESET()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || { curve.set(vec![0.0, 0.0, 1.0, 1.0]); cx.emit(CurvesPanelEvent::Reset) })
                )
        })
    })
}
