//! 1333 LatencyIndicator: the delay through the audio system: input, output and round-trip times, the buffer size to choose, and a warning when the round trip is long. (compose 39f40aa2)

use ely_nsh_base::{CalloutVariant, KpiStripVariant, Size, StackVariant, TextVariant, callout, kpi_strip, segmented_control, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LatencyIndicator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LatencyIndicatorProps {
    /// The input latency in ms.
    #[prop(default)]
    pub input: Prop<f32>,
    /// The output latency in ms.
    #[prop(default)]
    pub output: Prop<f32>,
    /// The buffer sizes in samples.
    #[prop(default)]
    pub buffers: Prop<Vec<SharedString>>,
    /// The buffer in use.
    #[prop(default)]
    pub buffer: Prop<u32>,
    /// Strip or ink figures.
    #[prop(default)]
    pub variant: Prop<LatencyIndicatorVariant>,
}

/// The looks of [`LatencyIndicator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LatencyIndicatorVariant {
    /// A strip.
    #[default]
    Strip,
    /// Ink.
    Ink,
}

/// What a [`LatencyIndicator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LatencyIndicatorEvent {
    /// Another buffer size was chosen.
    #[args(size)]
    Buffer(u32),
}

/// the delay through the audio system: input, output and round-trip times, the buffer size to choose, and a warning when the round trip is long.
#[component]
pub fn LatencyIndicator(props: LatencyIndicatorProps, cx: Scope<LatencyIndicatorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let trip = move || props.input.get() + props.output.get();
            let figures = move || vec![SharedString::from(format!("{:.1}", props.input.get())), SharedString::from(format!("{:.1}", props.output.get())), SharedString::from(format!("{:.1}", trip()))];
            let note = dynamic(move || if trip() > 12.0 { callout().title(copy::LA_SLOW()).body(copy::LA_SLOW_BODY()).variant(CalloutVariant::Warning).into_element() } else { text().variant(TextVariant::Muted).text(SharedString::from(copy::LA_FINE())).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::LA_FIGURES()).items(split(copy::LA_NAMES())).values(Prop::bind(figures))
                        .variant(Prop::bind(move || match props.variant.get() { LatencyIndicatorVariant::Strip => KpiStripVariant::Strip, LatencyIndicatorVariant::Ink => KpiStripVariant::Ink }))
                )
                .child(
                    segmented_control().label(copy::LA_BUFFER()).items(props.buffers).value(props.buffer).size(Size::Small).on_change(move |i: &u32| cx.emit(LatencyIndicatorEvent::Buffer(*i)))
                )
                .child(
                    note
                )
        })
    })
}
