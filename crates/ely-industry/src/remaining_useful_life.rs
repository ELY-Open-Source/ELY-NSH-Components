//! 2213 RemainingUsefulLife: how long a part has left: the life used on a ring, the days left on a readout, the health trend, and how sure the forecast is. (compose 0b56c0d9)

use ely_nsh_base::{CaptionVariant, HeadingVariant, ProgressRingVariant, SegmentDisplayVariant, Size, SparklineVariant, StackVariant, caption, heading, progress_ring, segment_display, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RemainingUsefulLife`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RemainingUsefulLifeProps {
    /// The part.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Life used, 0 to 100 percent.
    #[prop(default)]
    pub used: Prop<f64>,
    /// Days left.
    #[prop(default)]
    pub days: Prop<f64>,
    /// Health index over time, oldest first.
    #[prop(default)]
    pub history: Prop<Vec<f64>>,
    /// Forecast confidence, 0 to 100 percent.
    #[prop(default)]
    pub confidence: Prop<f64>,
    /// Ticks or segments.
    #[prop(default)]
    pub variant: Prop<RemainingUsefulLifeVariant>,
}

/// The looks of [`RemainingUsefulLife`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RemainingUsefulLifeVariant {
    /// Ticks.
    #[default]
    Ticks,
    /// Segments.
    Segments,
}

/// how long a part has left: the life used on a ring, the days left on a readout, the health trend, and how sure the forecast is.
#[component]
pub fn RemainingUsefulLife(props: RemainingUsefulLifeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.name).variant(HeadingVariant::Section)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            progress_ring().label(copy::RU_USED()).value(props.used).format(copy::RU_PERCENT()).size(Size::Large)
                                .variant(Prop::bind(move || match props.variant.get() { RemainingUsefulLifeVariant::Ticks => ProgressRingVariant::Ticks, RemainingUsefulLifeVariant::Segments => ProgressRingVariant::Segments }))
                        )
                        .child(
                            segment_display().label(copy::RU_DAYS()).value(Prop::bind(move || SharedString::from(format!("{:.0}", props.days.get())))).unit(copy::RU_DAY_UNIT()).places(4u32).variant(SegmentDisplayVariant::Lcd)
                        )
                )
                .child(
                    sparkline().label(copy::RU_HEALTH()).values(props.history).variant(SparklineVariant::Line)
                )
                .child(
                    caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::RU_CONFIDENCE().replace("{n}", &format!("{:.0}", props.confidence.get())))))
                )
        })
    })
}
