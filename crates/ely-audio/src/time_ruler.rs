//! 1279 TimeRuler: the song's time ruler: a rail to move the playhead, the position as a big readout in bars or in minutes, and a key to switch. (compose 39f40aa2)

use ely_nsh_base::{ScrubberVariant, SegmentDisplayVariant, Size, StackVariant, scrubber, segment_display, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TimeRuler`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TimeRulerProps {
    /// The playhead in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// The song length in seconds.
    #[prop(default)]
    pub duration: Prop<f64>,
    /// Beats per minute; a bar is four beats.
    #[prop(default)]
    pub tempo: Prop<f32>,
    /// LED or LCD readout.
    #[prop(default)]
    pub variant: Prop<TimeRulerVariant>,
}

/// The looks of [`TimeRuler`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TimeRulerVariant {
    /// An LED readout.
    #[default]
    Led,
    /// An LCD readout.
    Lcd,
}

/// What a [`TimeRuler`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimeRulerEvent {
    /// The playhead moved.
    #[args(seconds)]
    Seek(f64),
    /// The readout changed: 0 bars, 1 minutes.
    #[args(format)]
    Format(u32),
}

/// the song's time ruler: a rail to move the playhead, the position as a big readout in bars or in minutes, and a key to switch.
#[component]
pub fn TimeRuler(props: TimeRulerProps, cx: Scope<TimeRulerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let head = signal(props.at.get_untracked());
            effect(move || head.set(props.at.get()));
            let format = signal(0u32);
            let readout = move || { let t = head.get(); if format.get() == 0 { let beats = t * props.tempo.get().max(1.0) as f64 / 60.0; format!("{:03}.{}", (beats / 4.0) as u32 + 1, (beats % 4.0) as u32 + 1) } else { format!("{:02}:{:04.1}", (t / 60.0) as u32, t % 60.0) } };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::TR_POSITION()).value(Prop::bind(move || SharedString::from(readout()))).unit(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::TR_UNITS()).into_iter().nth(format.get() as usize).unwrap_or_default()))).places(8).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { TimeRulerVariant::Led => SegmentDisplayVariant::Led, TimeRulerVariant::Lcd => SegmentDisplayVariant::Lcd }))
                        )
                        .child(
                            segmented_control().label(copy::TR_FORMAT()).items(split(copy::TR_FORMATS())).value(Prop::bind(move || format.get())).size(Size::Small).on_change(move |i: &u32| { format.set(*i); cx.emit(TimeRulerEvent::Format(*i)) })
                        )
                )
                .child(
                    scrubber().label(copy::TR_RAIL()).value(Prop::bind(move || head.get())).duration(props.duration).buffer_label(copy::TR_LOADED()).variant(ScrubberVariant::Rail).on_seek(move |s: &f64| { head.set(*s); cx.emit(TimeRulerEvent::Seek(*s)) })
                )
        })
    })
}
