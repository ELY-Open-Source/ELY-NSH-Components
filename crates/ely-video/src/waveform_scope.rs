//! 1411 WaveformScope: the waveform scope: the frame's levels as a trace, the view to show, and the brightest level in IRE. (compose dd463052)

use ely_nsh_base::{MonoReadoutVariant, OscilloscopeVariant, Size, StackVariant, mono_readout, oscilloscope, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WaveformScope`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WaveformScopeProps {
    /// The level trace across the frame, -1 to 1.
    #[prop(default)]
    pub samples: Prop<Vec<f32>>,
    /// The brightest level in IRE.
    #[prop(default)]
    pub peak: Prop<f32>,
    /// Inverse or outline screen.
    #[prop(default)]
    pub variant: Prop<WaveformScopeVariant>,
}

/// The looks of [`WaveformScope`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WaveformScopeVariant {
    /// A dark screen.
    #[default]
    Inverse,
    /// A light screen.
    Outline,
}

/// What a [`WaveformScope`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WaveformScopeEvent {
    /// The view changed: 0 luma, 1 RGB parade, 2 overlay.
    #[args(view)]
    View(u32),
}

/// the waveform scope: the frame's levels as a trace, the view to show, and the brightest level in IRE.
#[component]
pub fn WaveformScope(props: WaveformScopeProps, cx: Scope<WaveformScopeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    oscilloscope().samples(props.samples).rate(0.0).label(copy::WS_SCOPE())
                        .variant(Prop::bind(move || match props.variant.get() { WaveformScopeVariant::Inverse => OscilloscopeVariant::Inverse, WaveformScopeVariant::Outline => OscilloscopeVariant::Outline }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::WS_VIEW()).items(split(copy::WS_VIEWS())).size(Size::Small).on_change(move |i: &u32| cx.emit(WaveformScopeEvent::View(*i)))
                        )
                        .child(
                            mono_readout().label(copy::WS_PEAK()).value(Prop::bind(move || SharedString::from(format!("{:.0}", props.peak.get())))).unit(copy::WS_IRE()).places(4).variant(MonoReadoutVariant::Lcd).size(Size::Small)
                        )
                )
        })
    })
}
