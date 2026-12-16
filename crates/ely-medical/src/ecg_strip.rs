//! 0887 EcgStrip: an ECG on a scope: the trace sweeping at the heart rate, the rate large on segments, the PR, QRS and QT intervals, and the lead picked. (compose 7c58d73b)

use ely_nsh_base::{OscilloscopeVariant, SegmentDisplayVariant, Size, StackVariant, kpi_strip, oscilloscope, segment_display, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EcgStrip`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EcgStripProps {
    /// One heartbeat, -1 to 1.
    #[prop(default)]
    pub beat: Prop<Vec<f32>>,
    /// Beats per minute.
    #[prop(default)]
    pub rate: Prop<f32>,
    /// PR, QRS and QT, with units.
    #[prop(default)]
    pub intervals: Prop<Vec<SharedString>>,
    /// The leads.
    #[prop(default)]
    pub leads: Prop<Vec<SharedString>>,
    /// Inverse or outline scope.
    #[prop(default)]
    pub variant: Prop<EcgStripVariant>,
    /// The grid cell.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`EcgStrip`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EcgStripVariant {
    /// An inverse scope.
    #[default]
    Inverse,
    /// An outline scope.
    Outline,
}

/// What a [`EcgStrip`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EcgStripEvent {
    /// Another lead was picked.
    #[args(lead)]
    Lead(u32),
}

/// an ECG on a scope: the trace sweeping at the heart rate, the rate large on segments, the PR, QRS and QT intervals, and the lead picked.
#[component]
pub fn EcgStrip(props: EcgStripProps, cx: Scope<EcgStripEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::EG_RATE()).value(Prop::bind(move || SharedString::from(format!("{:.0}", props.rate.get())))).unit(copy::EG_BPM()).places(3).variant(SegmentDisplayVariant::Led)
                        )
                        .child(
                            kpi_strip().label(copy::EG_INTERVALS()).items(split(copy::EG_INTERVAL_NAMES())).values(props.intervals)
                        )
                )
                .child(
                    oscilloscope().samples(props.beat).rate(Prop::bind(move || props.rate.get() / 60.0)).label(copy::EG_TRACE()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { EcgStripVariant::Inverse => OscilloscopeVariant::Inverse, EcgStripVariant::Outline => OscilloscopeVariant::Outline }))
                )
                .child(
                    segmented_nav().label(copy::EG_LEAD()).items(props.leads).current(1).size(Size::Small).on_change(move |i: &u32| cx.emit(EcgStripEvent::Lead(*i)))
                )
        })
    })
}
