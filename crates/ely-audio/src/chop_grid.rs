//! 1338 ChopGrid: a loop cut into slices: the slicer with its cut markers and snap mode, and a pad per slice to play it. (compose 39f40aa2)

use ely_nsh_base::{DrumPadEvent, DrumPadVariant, SampleSlicerEvent, SampleSlicerVariant, Size, StackVariant, drum_pad, sample_slicer, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChopGrid`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChopGridProps {
    /// The loop's peaks, 0 to 1.
    #[prop(default)]
    pub peaks: Prop<Vec<f32>>,
    /// The cut markers as shares of the loop, 0 to 1.
    #[prop(default)]
    pub cuts: Prop<Vec<f32>>,
    /// The loop length in seconds.
    #[prop(default)]
    pub duration: Prop<f32>,
    /// Paper or ink lane.
    #[prop(default)]
    pub variant: Prop<ChopGridVariant>,
}

/// The looks of [`ChopGrid`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChopGridVariant {
    /// A paper lane.
    #[default]
    Paper,
    /// An ink lane.
    Ink,
}

/// What a [`ChopGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChopGridEvent {
    /// A slice was played.
    #[args(slice)]
    Play(u32),
    /// A marker moved.
    #[args(marker, share)]
    Move(u32, f32),
    /// The snap mode changed.
    #[args(mode)]
    Mode(u32),
}

/// a loop cut into slices: the slicer with its cut markers and snap mode, and a pad per slice to play it.
#[component]
pub fn ChopGrid(props: ChopGridProps, cx: Scope<ChopGridEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pads = move || (0..=props.cuts.with(|c| c.len())).map(|i| SharedString::from(copy::CG_SLICE().replace("{n}", &(i + 1).to_string()))).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    sample_slicer().label(copy::CG_SLICER()).peaks(props.peaks).values(props.cuts).duration(props.duration).modes(split(copy::CG_MODES())).labels(split(copy::CG_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ChopGridVariant::Paper => SampleSlicerVariant::Paper, ChopGridVariant::Ink => SampleSlicerVariant::Ink }))
                        .on_play(move |i: &u32| cx.emit(ChopGridEvent::Play(*i)))
                        .on_move(move |e: &SampleSlicerEvent| if let SampleSlicerEvent::Move(m, x) = e { cx.emit(ChopGridEvent::Move(*m, *x)) })
                        .on_mode(move |i: &u32| cx.emit(ChopGridEvent::Mode(*i)))
                )
                .child(
                    drum_pad().pads(Prop::bind(pads)).labels(split(copy::CG_PAD_WORDS())).variant(DrumPadVariant::Ink).size(Size::Small)
                        .on_hit(move |e: &DrumPadEvent| { let DrumPadEvent::Hit(p, _) = e; cx.emit(ChopGridEvent::Play(*p)) })
                )
        })
    })
}
