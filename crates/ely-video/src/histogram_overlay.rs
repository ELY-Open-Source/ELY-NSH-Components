//! 1460 HistogramOverlay: a small live histogram over the picture, with lamps when the shadows or highlights clip. (compose dd463052)

use ely_nsh_base::{LedIndicatorVariant, Size, SparklineVariant, StackVariant, led_indicator, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HistogramOverlay`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HistogramOverlayProps {
    /// The counts from dark to bright.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// What clips: 0 nothing, 1 shadows, 2 highlights, 3 both.
    #[prop(default)]
    pub clipping: Prop<u32>,
    /// Bars or a line.
    #[prop(default)]
    pub variant: Prop<HistogramOverlayVariant>,
}

/// The looks of [`HistogramOverlay`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HistogramOverlayVariant {
    /// Bars.
    #[default]
    Bars,
    /// A line.
    Line,
}

/// a small live histogram over the picture, with lamps when the shadows or highlights clip.
#[component]
pub fn HistogramOverlay(props: HistogramOverlayProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let lamp = move |label: SharedString, bit: u32| led_indicator().label(label).lit(Prop::bind(move || props.clipping.get() & bit != 0)).on(copy::HO_CLIPS()).off(copy::HO_CLEAN()).variant(LedIndicatorVariant::Signal).size(Size::Small);
            stack().variant(StackVariant::Column)
                .child(
                    sparkline().label(copy::HO_LABEL()).values(props.values)
                        .variant(Prop::bind(move || match props.variant.get() { HistogramOverlayVariant::Bars => SparklineVariant::Bars, HistogramOverlayVariant::Line => SparklineVariant::Line }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            lamp(copy::HO_SHADOWS(), 1)
                        )
                        .child(
                            lamp(copy::HO_HIGHLIGHTS(), 2)
                        )
                )
        })
    })
}
