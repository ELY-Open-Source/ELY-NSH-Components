//! 1640 SpeedLimitSign: the speed limit sign for the road, and a lamp that lights while the car is over it. (compose eaaaed5c)

use ely_nsh_base::{FrameVariant, HeadingVariant, LedIndicatorVariant, StackVariant, frame, heading, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SpeedLimitSign`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SpeedLimitSignProps {
    /// The limit.
    #[prop(default)]
    pub limit: Prop<f64>,
    /// The speed now.
    #[prop(default)]
    pub speed: Prop<f64>,
    /// Bracket or ruler sign.
    #[prop(default)]
    pub variant: Prop<SpeedLimitSignVariant>,
}

/// The looks of [`SpeedLimitSign`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpeedLimitSignVariant {
    /// A bracket sign.
    #[default]
    Bracket,
    /// A ruler sign.
    Ruler,
}

/// the speed limit sign for the road, and a lamp that lights while the car is over it.
#[component]
pub fn SpeedLimitSign(props: SpeedLimitSignProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    frame().tag(copy::SL_TAG()).variant(Prop::bind(move || match props.variant.get() { SpeedLimitSignVariant::Bracket => FrameVariant::Bracket, SpeedLimitSignVariant::Ruler => FrameVariant::Ruler }))
                        .child(
                            heading().text(Prop::bind(move || SharedString::from(format!("{:.0}", props.limit.get())))).variant(HeadingVariant::Display)
                        )
                )
                .child(
                    led_indicator().label(copy::SL_OVER()).lit(Prop::bind(move || props.speed.get() > props.limit.get())).on(copy::SL_FAST()).off(copy::SL_WITHIN()).variant(LedIndicatorVariant::Accent)
                )
        })
    })
}
