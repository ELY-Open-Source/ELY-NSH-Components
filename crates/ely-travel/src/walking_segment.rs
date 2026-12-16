//! 1763 WalkingSegment: a walk between rides: its time, distance and climb, the climb as a small trace, and the turns in order. (compose cd2e5442)

use ely_nsh_base::{KpiStripVariant, ListVariant, SparklineVariant, StackVariant, kpi_strip, list, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WalkingSegment`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WalkingSegmentProps {
    /// Time, distance and climb, as shown.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Height along the walk, in metres.
    #[prop(default)]
    pub climb: Prop<Vec<f64>>,
    /// The turns, in order.
    #[prop(default)]
    pub turns: Prop<Vec<SharedString>>,
    /// A line or bars.
    #[prop(default)]
    pub variant: Prop<WalkingSegmentVariant>,
}

/// The looks of [`WalkingSegment`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WalkingSegmentVariant {
    /// A line.
    #[default]
    Line,
    /// Bars.
    Bars,
}

/// a walk between rides: its time, distance and climb, the climb as a small trace, and the turns in order.
#[component]
pub fn WalkingSegment(props: WalkingSegmentProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            kpi_strip().label(copy::WS_FIGURES()).items(split(copy::WS_ITEMS())).values(props.figures).variant(KpiStripVariant::Ink)
                        )
                        .child(
                            sparkline().label(copy::WS_CLIMB()).values(props.climb).unit(copy::WS_UNIT())
                                .variant(Prop::bind(move || match props.variant.get() { WalkingSegmentVariant::Line => SparklineVariant::Line, WalkingSegmentVariant::Bars => SparklineVariant::Bars }))
                        )
                )
                .child(
                    list().label(copy::WS_TURNS()).items(props.turns).empty(copy::WS_EMPTY()).variant(ListVariant::Index)
                )
        })
    })
}
