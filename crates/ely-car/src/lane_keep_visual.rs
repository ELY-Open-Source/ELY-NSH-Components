//! 1623 LaneKeepVisual: lane keeping: a lamp for each lane line seen, the car's drift from the lane centre as a trace, and what the assist is doing. (compose eaaaed5c)

use ely_nsh_base::{FrameVariant, LedIndicatorVariant, SparklineVariant, StackVariant, TextVariant, frame, led_indicator, sparkline, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LaneKeepVisual`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LaneKeepVisualProps {
    /// The lines seen: 0 none, 1 left, 2 right, 3 both.
    #[prop(default)]
    pub lanes: Prop<u32>,
    /// The drift from the lane centre, oldest first.
    #[prop(default)]
    pub drift: Prop<Vec<f64>>,
    /// A line or bar trace.
    #[prop(default)]
    pub variant: Prop<LaneKeepVisualVariant>,
}

/// The looks of [`LaneKeepVisual`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LaneKeepVisualVariant {
    /// A line trace.
    #[default]
    Line,
    /// A bar trace.
    Bars,
}

/// lane keeping: a lamp for each lane line seen, the car's drift from the lane centre as a trace, and what the assist is doing.
#[component]
pub fn LaneKeepVisual(props: LaneKeepVisualProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            frame().tag(copy::LK_TAG()).variant(FrameVariant::Bracket)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            stack().variant(StackVariant::Row)
                                .child(
                                    led_indicator().label(copy::LK_LEFT()).lit(Prop::bind(move || props.lanes.get() & 1 == 1)).on(copy::LK_SEEN()).off(copy::LK_LOST()).variant(LedIndicatorVariant::Signal)
                                )
                                .child(
                                    sparkline().label(copy::LK_DRIFT()).values(props.drift).unit(copy::LK_UNIT())
                                        .variant(Prop::bind(move || match props.variant.get() { LaneKeepVisualVariant::Line => SparklineVariant::Line, LaneKeepVisualVariant::Bars => SparklineVariant::Bars }))
                                )
                                .child(
                                    led_indicator().label(copy::LK_RIGHT()).lit(Prop::bind(move || props.lanes.get() & 2 == 2)).on(copy::LK_SEEN()).off(copy::LK_LOST()).variant(LedIndicatorVariant::Signal)
                                )
                        )
                        .child(
                            text().text(Prop::bind(move || SharedString::from(if props.lanes.get() == 3 { copy::LK_HOLDING() } else { copy::LK_WAITING() }))).variant(TextVariant::Muted)
                        )
                )
        })
    })
}
