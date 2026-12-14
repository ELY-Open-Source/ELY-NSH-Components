//! 1400 ProgramMonitor: the edit as it plays: the picture, the transport keys, the timecode, and the view size. (compose dd463052)

use ely_nsh_base::{MonoReadoutVariant, Size, StackVariant, TransportKeyVariant, VideoFrameVariant, mono_readout, segmented_control, stack, transport_key, video_frame};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProgramMonitor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProgramMonitorProps {
    /// The render or stream.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The sequence name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The playhead in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// It plays.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// Transport keys or strip.
    #[prop(default)]
    pub variant: Prop<ProgramMonitorVariant>,
}

/// The looks of [`ProgramMonitor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProgramMonitorVariant {
    /// Transport keys.
    #[default]
    Keys,
    /// A transport strip.
    Strip,
}

/// What a [`ProgramMonitor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProgramMonitorEvent {
    /// Play or pause was pressed.
    #[args(on)]
    Play(bool),
    /// Stop was pressed.
    Stop,
    /// The view size changed: 0 fit, 1 half, 2 full.
    #[args(size)]
    Fit(u32),
}

/// the edit as it plays: the picture, the transport keys, the timecode, and the view size.
#[component]
pub fn ProgramMonitor(props: ProgramMonitorProps, cx: Scope<ProgramMonitorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let tc = |t: f64| { let f = (t * 24.0).round() as u64; format!("{:02}:{:02}:{:02}:{:02}", f / 86400, f / 1440 % 60, f / 24 % 60, f % 24) };
            stack().variant(StackVariant::Column)
                .child(
                    video_frame().src(props.src).title(props.name).timecode(copy::PM_TIMECODE()).live(copy::PM_LIVE()).paused(copy::PM_PAUSED()).play(copy::PM_PLAY()).pause(copy::PM_PAUSE()).variant(VideoFrameVariant::Monitor)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            transport_key().labels(split(copy::PM_KEYS())).playing(props.playing).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { ProgramMonitorVariant::Keys => TransportKeyVariant::Keys, ProgramMonitorVariant::Strip => TransportKeyVariant::Strip }))
                                .on_play(move || cx.emit(ProgramMonitorEvent::Play(true))).on_pause(move || cx.emit(ProgramMonitorEvent::Play(false))).on_stop(move || cx.emit(ProgramMonitorEvent::Stop))
                        )
                        .child(
                            mono_readout().label(copy::PM_POSITION()).value(Prop::bind(move || SharedString::from(tc(props.at.get())))).places(11).variant(MonoReadoutVariant::Lcd).size(Size::Small)
                        )
                )
                .child(
                    segmented_control().label(copy::PM_VIEW()).items(split(copy::PM_FITS())).size(Size::Small).on_change(move |i: &u32| cx.emit(ProgramMonitorEvent::Fit(*i)))
                )
        })
    })
}
