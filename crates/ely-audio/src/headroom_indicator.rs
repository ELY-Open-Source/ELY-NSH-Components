//! 1309 HeadroomIndicator: how much room is left before clipping: the peak as a bar of LEDs, the headroom left as a big figure, and a lamp lit once the peak passes the ceiling. (compose 39f40aa2)

use ely_nsh_base::{LedBarVariant, LedIndicatorVariant, SegmentDisplayVariant, Size, StackVariant, led_bar, led_indicator, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HeadroomIndicator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HeadroomIndicatorProps {
    /// The peak in dBFS, -60 to 0.
    #[prop(default)]
    pub peak: Prop<f32>,
    /// The ceiling in dBFS.
    #[prop(default)]
    pub ceiling: Prop<f32>,
    /// LED or LCD figure.
    #[prop(default)]
    pub variant: Prop<HeadroomIndicatorVariant>,
}

/// The looks of [`HeadroomIndicator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HeadroomIndicatorVariant {
    /// An LED figure.
    #[default]
    Led,
    /// An LCD figure.
    Lcd,
}

/// how much room is left before clipping: the peak as a bar of LEDs, the headroom left as a big figure, and a lamp lit once the peak passes the ceiling.
#[component]
pub fn HeadroomIndicator(props: HeadroomIndicatorProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let left = move || props.ceiling.get() - props.peak.get();
            stack().variant(StackVariant::Column)
                .child(
                    led_bar().label(copy::HR_PEAK()).value(Prop::bind(move || ((props.peak.get() + 60.0) / 60.0).clamp(0.0, 1.0))).readout(copy::HR_PEAK_READOUT()).segments(20).variant(LedBarVariant::Block).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::HR_LEFT()).value(Prop::bind(move || SharedString::from(format!("{:.1}", left())))).unit(copy::HR_UNIT()).places(5).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { HeadroomIndicatorVariant::Led => SegmentDisplayVariant::Led, HeadroomIndicatorVariant::Lcd => SegmentDisplayVariant::Lcd }))
                        )
                        .child(
                            led_indicator().label(copy::HR_OVER()).lit(Prop::bind(move || left() < 0.0)).on(copy::HR_OVER_ON()).off(copy::HR_OVER_OFF()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                        )
                )
        })
    })
}
