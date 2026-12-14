//! 1273 ArrangementView: a song laid out in time: section blocks on each track, a loop brace over the bars, and the transport keys. (compose 39f40aa2)

use ely_nsh_base::{HeadingVariant, LoopBraceEvent, Size, SongArrangerVariant, StackVariant, TransportKeyVariant, heading, loop_brace, song_arranger, stack, transport_key};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ArrangementView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ArrangementViewProps {
    /// The section names.
    #[prop(default)]
    pub sections: Prop<Vec<SharedString>>,
    /// The track names, top to bottom.
    #[prop(default)]
    pub tracks: Prop<Vec<SharedString>>,
    /// The blocks as flat quads: section, track, first bar, length in bars.
    #[prop(default)]
    pub blocks: Prop<Vec<u32>>,
    /// Bars on the ruler, 4 to 64.
    #[prop(default)]
    pub bars: Prop<u32>,
    /// Paper or ink blocks.
    #[prop(default)]
    pub variant: Prop<ArrangementViewVariant>,
}

/// The looks of [`ArrangementView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ArrangementViewVariant {
    /// Paper blocks.
    #[default]
    Paper,
    /// Ink blocks.
    Ink,
}

/// What a [`ArrangementView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ArrangementViewEvent {
    /// A block was chosen.
    #[args(block)]
    Select(u32),
    /// The loop moved: first bar and the bar after the last.
    #[args(start, end)]
    Loop(u32, u32),
    /// The transport started or stopped.
    #[args(running)]
    Play(bool),
}

/// a song laid out in time: section blocks on each track, a loop brace over the bars, and the transport keys.
#[component]
pub fn ArrangementView(props: ArrangementViewProps, cx: Scope<ArrangementViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let playing = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::AV_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    loop_brace().label(copy::AV_LOOP()).values(vec![0, 4]).total(Prop::bind(move || props.bars.get().clamp(4, 64))).labels(split(copy::AV_LOOP_WORDS())).size(Size::Small)
                        .on_change(move |e: &LoopBraceEvent| { let LoopBraceEvent::Change(a, b) = e; cx.emit(ArrangementViewEvent::Loop(*a, *b)) })
                )
                .child(
                    song_arranger().label(copy::AV_LABEL()).sections(props.sections).tracks(props.tracks).values(props.blocks).labels(split(copy::AV_WORDS())).playing(Prop::bind(move || playing.get()))
                        .variant(Prop::bind(move || match props.variant.get() { ArrangementViewVariant::Paper => SongArrangerVariant::Paper, ArrangementViewVariant::Ink => SongArrangerVariant::Ink }))
                        .on_select(move |i: &u32| cx.emit(ArrangementViewEvent::Select(*i)))
                )
                .child(
                    transport_key().labels(split(copy::AV_KEYS())).playing(Prop::bind(move || playing.get())).variant(TransportKeyVariant::Strip).size(Size::Small)
                        .on_play(move || { playing.set(true); cx.emit(ArrangementViewEvent::Play(true)) })
                        .on_pause(move || { playing.set(false); cx.emit(ArrangementViewEvent::Play(false)) })
                        .on_stop(move || { playing.set(false); cx.emit(ArrangementViewEvent::Play(false)) })
                )
        })
    })
}
