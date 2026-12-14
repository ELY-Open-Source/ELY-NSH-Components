//! 2179 FpsCounter: how fast the game runs: frames per second on a segment readout, each frame's time as bars against the budget, and the slowest frames in milliseconds. (compose d6285785)

use ely_nsh_base::{CaptionVariant, SegmentDisplayVariant, Size, SparklineVariant, StackVariant, caption, segment_display, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FpsCounter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FpsCounterProps {
    /// Frames per second now.
    #[prop(default)]
    pub fps: Prop<f64>,
    /// Recent frame times, in milliseconds.
    #[prop(default)]
    pub times: Prop<Vec<f64>>,
    /// The frame budget, in milliseconds.
    #[prop(default)]
    pub budget: Prop<f64>,
    /// LED or LCD digits.
    #[prop(default)]
    pub variant: Prop<FpsCounterVariant>,
}

/// The looks of [`FpsCounter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FpsCounterVariant {
    /// LED digits.
    #[default]
    Led,
    /// LCD digits.
    Lcd,
}

/// how fast the game runs: frames per second on a segment readout, each frame's time as bars against the budget, and the slowest frames in milliseconds.
#[component]
pub fn FpsCounter(props: FpsCounterProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let p95 = move || props.times.with(|t| { let mut s = t.clone(); s.sort_by(|a, b| a.total_cmp(b)); s.get(((s.len() as f64 * 0.95) as usize).min(s.len().saturating_sub(1))).copied().unwrap_or(0.0) });
            stack().variant(StackVariant::Row)
                .child(
                    segment_display().label(copy::FC_FPS()).value(Prop::bind(move || SharedString::from(format!("{:.0}", props.fps.get())))).unit(copy::FC_UNIT()).places(3u32)
                        .variant(Prop::bind(move || match props.variant.get() { FpsCounterVariant::Led => SegmentDisplayVariant::Led, FpsCounterVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            sparkline().label(copy::FC_TIMES()).values(props.times).unit(copy::FC_MS()).variant(SparklineVariant::Bars).size(Size::Small)
                        )
                        .child(
                            caption().variant(CaptionVariant::Note)
                                .text(Prop::bind(move || SharedString::from(copy::FC_P95().replace("{n}", &format!("{:.2}", p95())).replace("{budget}", &format!("{:.2}", props.budget.get())))))
                        )
                )
        })
    })
}
