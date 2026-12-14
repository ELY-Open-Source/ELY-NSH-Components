//! 1354 GatePanel: a noise gate: the signal on a scope, the threshold that opens it, a lamp lit while it is open, and how far it closes. (compose 39f40aa2)

use ely_nsh_base::{LedIndicatorVariant, NumberRange, OscilloscopeVariant, Size, SliderVariant, StackVariant, knob, led_indicator, oscilloscope, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GatePanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GatePanelProps {
    /// One period of the signal, -1 to 1.
    #[prop(default)]
    pub samples: Prop<Vec<f32>>,
    /// The threshold in dB, -80 to 0.
    #[prop(default)]
    pub threshold: Prop<f64>,
    /// The gate is open.
    #[prop(default)]
    pub open: Prop<bool>,
    /// How far it closes in dB, 0 to 80.
    #[prop(default)]
    pub range: Prop<f32>,
    /// Inverse or outline scope.
    #[prop(default)]
    pub variant: Prop<GatePanelVariant>,
}

/// The looks of [`GatePanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GatePanelVariant {
    /// An inverse scope.
    #[default]
    Inverse,
    /// An outlined scope.
    Outline,
}

/// What a [`GatePanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GatePanelEvent {
    /// The threshold moved.
    #[args(db)]
    Threshold(f64),
    /// The range moved.
    #[args(db)]
    Range(f32),
}

/// a noise gate: the signal on a scope, the threshold that opens it, a lamp lit while it is open, and how far it closes.
#[component]
pub fn GatePanel(props: GatePanelProps, cx: Scope<GatePanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            oscilloscope().label(copy::GA_SCOPE()).samples(props.samples).rate(0.0).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { GatePanelVariant::Inverse => OscilloscopeVariant::Inverse, GatePanelVariant::Outline => OscilloscopeVariant::Outline }))
                        )
                        .child(
                            led_indicator().label(copy::GA_STATE()).lit(props.open).on(copy::GA_OPEN()).off(copy::GA_SHUT()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                        )
                )
                .child(
                    slider().label(copy::GA_THRESHOLD()).format(copy::GA_DB()).value(Prop::bind(move || vec![props.threshold.get()])).range(NumberRange::new(-80.0, 0.0, 0.5)).variant(SliderVariant::Bar).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| cx.emit(GatePanelEvent::Threshold(v.first().copied().unwrap_or(0.0))))
                )
                .child(
                    knob().label(copy::GA_RANGE()).value(props.range).min(0.0).max(80.0).step(1.0).size(Size::Small).on_change(move |v: &f32| cx.emit(GatePanelEvent::Range(*v)))
                )
        })
    })
}
