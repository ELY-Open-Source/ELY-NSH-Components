//! 1288 SessionGrid: a session of clips: totals for tracks, clips and tempo, then the grid of clip slots with a stop key under each track. (compose 39f40aa2)

use ely_nsh_base::{ClipLauncherEvent, ClipLauncherVariant, KpiStripVariant, Size, StackVariant, clip_launcher, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SessionGrid`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SessionGridProps {
    /// The track names, left to right.
    #[prop(default)]
    pub tracks: Prop<Vec<SharedString>>,
    /// The clip names, track by track and scene by scene; empty is an empty slot.
    #[prop(default)]
    pub clips: Prop<Vec<SharedString>>,
    /// Beats per minute.
    #[prop(default)]
    pub tempo: Prop<f32>,
    /// Paper or ink slots.
    #[prop(default)]
    pub variant: Prop<SessionGridVariant>,
}

/// The looks of [`SessionGrid`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SessionGridVariant {
    /// Paper slots.
    #[default]
    Paper,
    /// Ink slots.
    Ink,
}

/// What a [`SessionGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SessionGridEvent {
    /// A clip was launched.
    #[args(track, scene)]
    Launch(u32, u32),
    /// A track was stopped.
    #[args(track)]
    Stop(u32),
}

/// a session of clips: totals for tracks, clips and tempo, then the grid of clip slots with a stop key under each track.
#[component]
pub fn SessionGrid(props: SessionGridProps, cx: Scope<SessionGridEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let totals = move || vec![SharedString::from(props.tracks.with(|t| t.len()).to_string()), SharedString::from(props.clips.with(|c| c.iter().filter(|x| !x.is_empty()).count()).to_string()), SharedString::from(format!("{:.0}", props.tempo.get()))];
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::SN_TOTALS()).items(split(copy::SN_TOTAL_NAMES())).values(Prop::bind(totals)).variant(KpiStripVariant::Strip)
                )
                .child(
                    clip_launcher().label(copy::SN_GRID()).tracks(props.tracks).clips(props.clips).labels(split(copy::SN_WORDS())).tempo(props.tempo).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { SessionGridVariant::Paper => ClipLauncherVariant::Paper, SessionGridVariant::Ink => ClipLauncherVariant::Ink }))
                        .on_launch(move |e: &ClipLauncherEvent| if let ClipLauncherEvent::Launch(t, s) = e { cx.emit(SessionGridEvent::Launch(*t, *s)) })
                        .on_stop(move |t: &u32| cx.emit(SessionGridEvent::Stop(*t)))
                )
        })
    })
}
