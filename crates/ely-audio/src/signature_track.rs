//! 1281 SignatureTrack: the time signatures through the song: a metronome set to the signature now, and a table of where each signature starts. (compose 39f40aa2)

use ely_nsh_base::{MetronomeVariant, Size, StackVariant, data_table, metronome, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SignatureTrack`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SignatureTrackProps {
    /// The signatures, as beats/unit.
    #[prop(default)]
    pub meters: Prop<Vec<SharedString>>,
    /// The bar each change starts at, from 1.
    #[prop(default)]
    pub bars: Prop<Vec<u32>>,
    /// Each change's signature, an index into meters.
    #[prop(default)]
    pub changes: Prop<Vec<u32>>,
    /// Beats per minute.
    #[prop(default)]
    pub tempo: Prop<f32>,
    /// Panel or ink metronome.
    #[prop(default)]
    pub variant: Prop<SignatureTrackVariant>,
}

/// The looks of [`SignatureTrack`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SignatureTrackVariant {
    /// A panel face.
    #[default]
    Panel,
    /// An ink face.
    Ink,
}

/// What a [`SignatureTrack`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SignatureTrackEvent {
    /// Another signature was chosen.
    #[args(index)]
    Meter(u32),
    /// The click started or stopped.
    #[args(running)]
    Play(bool),
    /// A change was chosen.
    #[args(change)]
    Select(u32),
}

/// the time signatures through the song: a metronome set to the signature now, and a table of where each signature starts.
#[component]
pub fn SignatureTrack(props: SignatureTrackProps, cx: Scope<SignatureTrackEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let meter = signal(props.changes.with_untracked(|c| c.first().copied().unwrap_or(0)));
            let rows = move || props.bars.with(|b| b.iter().zip(props.changes.get()).map(|(bar, c)| vec![SharedString::from(bar.to_string()), props.meters.with(|m| m.get(c as usize).cloned().unwrap_or_default())]).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    metronome().label(copy::SG_CLICK()).value(props.tempo).meters(props.meters).meter(Prop::bind(move || meter.get())).labels(split(copy::SG_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { SignatureTrackVariant::Panel => MetronomeVariant::Panel, SignatureTrackVariant::Ink => MetronomeVariant::Ink }))
                        .on_meter(move |i: &u32| { meter.set(*i); cx.emit(SignatureTrackEvent::Meter(*i)) })
                        .on_play(move |v: &bool| cx.emit(SignatureTrackEvent::Play(*v)))
                )
                .child(
                    data_table().label(copy::SG_TABLE()).columns(split(copy::SG_COLUMNS())).rows(Prop::bind(rows)).empty(copy::SG_EMPTY()).size(Size::Small)
                        .on_select(move |i: &u32| { if let Some(c) = props.changes.with(|c| c.get(*i as usize).copied()) { meter.set(c) } cx.emit(SignatureTrackEvent::Select(*i)) })
                )
        })
    })
}
