//! 1324 VelocityCurve: how hard playing maps to loudness: the curve from played to sent velocity with presets, a slider to try a velocity, and the velocity it sends. (compose 39f40aa2)

use ely_nsh_base::{CurveEditorVariant, NumberRange, Size, SliderVariant, StackVariant, curve_editor, mono_readout, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VelocityCurve`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VelocityCurveProps {
    /// The curve as x, y pairs from 0 to 1.
    #[prop(default)]
    pub points: Prop<Vec<f64>>,
    /// Grid or dot plot.
    #[prop(default)]
    pub variant: Prop<VelocityCurveVariant>,
}

/// The looks of [`VelocityCurve`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VelocityCurveVariant {
    /// A gridded plot.
    #[default]
    Grid,
    /// A dotted plot.
    Dots,
}

/// What a [`VelocityCurve`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VelocityCurveEvent {
    /// The curve changed.
    #[args(points)]
    Change(Vec<f64>),
}

/// how hard playing maps to loudness: the curve from played to sent velocity with presets, a slider to try a velocity, and the velocity it sends.
#[component]
pub fn VelocityCurve(props: VelocityCurveProps, cx: Scope<VelocityCurveEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let curve = signal(props.points.get_untracked());
            effect(move || curve.set(props.points.get()));
            let probe = signal(64.0f64);
            let sent = move || { let x = probe.get() / 127.0; let p = curve.get(); let y = p.chunks(2).zip(p.chunks(2).skip(1)).find(|(a, b)| x >= a[0] && x <= b[0]).map(|(a, b)| if b[0] > a[0] { a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]) } else { a[1] }).unwrap_or(x); SharedString::from(format!("{:.0}", (y * 127.0).round())) };
            stack().variant(StackVariant::Column)
                .child(
                    curve_editor().label(copy::VY_CURVE()).points(props.points).presets(split(copy::VY_PRESETS())).labels(split(copy::VY_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { VelocityCurveVariant::Grid => CurveEditorVariant::Grid, VelocityCurveVariant::Dots => CurveEditorVariant::Dots }))
                        .on_change(move |v: &Vec<f64>| { curve.set(v.clone()); cx.emit(VelocityCurveEvent::Change(v.clone())) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            slider().label(copy::VY_TRY()).format(copy::VY_TRY_VALUE()).value(Prop::bind(move || vec![probe.get()])).range(NumberRange::new(1.0, 127.0, 1.0)).variant(SliderVariant::Bar).size(Size::Small).on_change(move |v: &Vec<f64>| probe.set(v.first().copied().unwrap_or(64.0)))
                        )
                        .child(
                            mono_readout().label(copy::VY_SENT()).value(Prop::bind(sent)).places(3).size(Size::Small)
                        )
                )
        })
    })
}
