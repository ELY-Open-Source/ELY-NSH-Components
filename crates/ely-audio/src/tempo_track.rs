//! 1280 TempoTrack: the song's tempo over time: the tempo now with a tap key, and a line of the tempo bar by bar. (compose 39f40aa2)

use ely_nsh_base::{BpmDisplayVariant, LineChartVariant, Size, StackVariant, bpm_display, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TempoTrack`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TempoTrackProps {
    /// The tempo at each bar.
    #[prop(default)]
    pub tempos: Prop<Vec<f64>>,
    /// The tempo now.
    #[prop(default)]
    pub tempo: Prop<f32>,
    /// An outside clock drives the tempo.
    #[prop(default)]
    pub connected: Prop<bool>,
    /// Line or area chart.
    #[prop(default)]
    pub variant: Prop<TempoTrackVariant>,
}

/// The looks of [`TempoTrack`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TempoTrackVariant {
    /// A line.
    #[default]
    Line,
    /// A filled area.
    Area,
}

/// What a [`TempoTrack`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TempoTrackEvent {
    /// Taps set a new tempo.
    #[args(tempo)]
    Change(f32),
}

/// the song's tempo over time: the tempo now with a tap key, and a line of the tempo bar by bar.
#[component]
pub fn TempoTrack(props: TempoTrackProps, cx: Scope<TempoTrackEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let ticks = move || props.tempos.with(|t| (1..=t.len()).map(|i| SharedString::from(i.to_string())).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    bpm_display().label(copy::TT_TEMPO()).value(props.tempo).labels(split(copy::TT_WORDS())).connected(props.connected).variant(BpmDisplayVariant::Lcd).size(Size::Small)
                        .on_change(move |v: &f32| cx.emit(TempoTrackEvent::Change(*v)))
                )
                .child(
                    line_chart().label(copy::TT_CHART()).series(vec![SharedString::from(copy::TT_SERIES())]).values(Prop::bind(move || vec![props.tempos.get()])).ticks(Prop::bind(ticks)).unit(copy::TT_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { TempoTrackVariant::Line => LineChartVariant::Line, TempoTrackVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
