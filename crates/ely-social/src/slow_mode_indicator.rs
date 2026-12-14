//! 1918 SlowModeIndicator: slow mode in a channel: its lamp, how often one may post, a ring that drains until the next message is allowed, and a key that says why. (compose 514165b9)

use ely_nsh_base::{CaptionVariant, LedIndicatorVariant, ProgressRingVariant, Size, StackVariant, TooltipVariant, caption, led_indicator, progress_ring, stack, tooltip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SlowModeIndicator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SlowModeIndicatorProps {
    /// Seconds between messages.
    #[prop(default)]
    pub interval: Prop<u32>,
    /// Seconds until the next message is allowed.
    #[prop(default)]
    pub remaining: Prop<f64>,
    /// Ticked or segmented ring.
    #[prop(default)]
    pub variant: Prop<SlowModeIndicatorVariant>,
}

/// The looks of [`SlowModeIndicator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SlowModeIndicatorVariant {
    /// A ticked ring.
    #[default]
    Ticks,
    /// A segmented ring.
    Segments,
}

/// slow mode in a channel: its lamp, how often one may post, a ring that drains until the next message is allowed, and a key that says why.
#[component]
pub fn SlowModeIndicator(props: SlowModeIndicatorProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    led_indicator().label(copy::SM_LABEL()).lit(Prop::bind(move || props.remaining.get() > 0.0)).on(copy::SM_WAIT()).off(copy::SM_READY()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                )
                .child(
                    caption().text(Prop::bind(move || SharedString::from(copy::SM_RATE().replace("{n}", &props.interval.get().to_string())))).variant(CaptionVariant::Note)
                )
                .child(
                    progress_ring().label(copy::SM_NEXT()).format(copy::SM_LEFT()).size(Size::Small)
                        .value(Prop::bind(move || (props.remaining.get() / props.interval.get().max(1) as f64).clamp(0.0, 1.0)))
                        .variant(Prop::bind(move || match props.variant.get() { SlowModeIndicatorVariant::Ticks => ProgressRingVariant::Ticks, SlowModeIndicatorVariant::Segments => ProgressRingVariant::Segments }))
                )
                .child(
                    tooltip().label(copy::SM_WHY()).text(copy::SM_WHY_TEXT()).variant(TooltipVariant::Outline).size(Size::Small)
                )
        })
    })
}
