//! 1499 TallyLight: a camera's tally: the program and preview lamps and the camera number. (compose dd463052)

use ely_nsh_base::{LedIndicatorVariant, SegmentDisplayVariant, Size, StackVariant, led_indicator, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TallyLight`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TallyLightProps {
    /// The camera number.
    #[prop(default)]
    pub camera: Prop<u32>,
    /// The tally: 0 off, 1 preview, 2 program.
    #[prop(default)]
    pub state: Prop<u32>,
    /// LED or LCD number.
    #[prop(default)]
    pub variant: Prop<TallyLightVariant>,
}

/// The looks of [`TallyLight`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TallyLightVariant {
    /// An LED number.
    #[default]
    Led,
    /// An LCD number.
    Lcd,
}

/// a camera's tally: the program and preview lamps and the camera number.
#[component]
pub fn TallyLight(props: TallyLightProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    led_indicator().label(copy::TL_PROGRAM()).lit(Prop::bind(move || props.state.get() == 2)).on(copy::TL_ON()).off(copy::TL_OFF()).variant(LedIndicatorVariant::Accent).size(Size::Large)
                )
                .child(
                    led_indicator().label(copy::TL_PREVIEW()).lit(Prop::bind(move || props.state.get() == 1)).on(copy::TL_ON()).off(copy::TL_OFF()).variant(LedIndicatorVariant::Signal).size(Size::Large)
                )
                .child(
                    segment_display().label(copy::TL_CAMERA()).value(Prop::bind(move || SharedString::from(props.camera.get().to_string()))).places(2)
                        .variant(Prop::bind(move || match props.variant.get() { TallyLightVariant::Led => SegmentDisplayVariant::Led, TallyLightVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
        })
    })
}
