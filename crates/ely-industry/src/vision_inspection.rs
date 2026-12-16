//! 2251 VisionInspection: a vision check: the golden image against the captured one to wipe between, the match score against the threshold, and a pass or fail lamp. (compose 247baaca)

use ely_nsh_base::{CaptionVariant, ImageCompareVariant, LedIndicatorVariant, StackVariant, caption, image_compare, led_indicator, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VisionInspection`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VisionInspectionProps {
    /// The golden image.
    #[prop(default)]
    pub golden: Prop<SharedString>,
    /// The captured image.
    #[prop(default)]
    pub captured: Prop<SharedString>,
    /// The match score, 0 to 100.
    #[prop(default)]
    pub score: Prop<f64>,
    /// The pass threshold, 0 to 100.
    #[prop(default)]
    pub threshold: Prop<f64>,
    /// A wipe or a fade.
    #[prop(default)]
    pub variant: Prop<VisionInspectionVariant>,
}

/// The looks of [`VisionInspection`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VisionInspectionVariant {
    /// A wipe.
    #[default]
    Wipe,
    /// A fade.
    Fade,
}

/// a vision check: the golden image against the captured one to wipe between, the match score against the threshold, and a pass or fail lamp.
#[component]
pub fn VisionInspection(props: VisionInspectionProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    image_compare().before(props.golden).after(props.captured).labels(split(copy::VI_SIDES())).value(0.5).ratio(1.5)
                        .variant(Prop::bind(move || match props.variant.get() { VisionInspectionVariant::Wipe => ImageCompareVariant::Wipe, VisionInspectionVariant::Fade => ImageCompareVariant::Fade }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::VI_SCORE()).value(Prop::bind(move || SharedString::from(format!("{:.1}", props.score.get())))).places(5u32)
                        )
                        .child(
                            caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::VI_THRESHOLD().replace("{n}", &format!("{:.0}", props.threshold.get())))))
                        )
                        .child(
                            led_indicator().label(copy::VI_RESULT()).lit(Prop::bind(move || props.score.get() >= props.threshold.get())).on(copy::VI_PASS()).off(copy::VI_FAIL()).variant(LedIndicatorVariant::Signal)
                        )
                )
        })
    })
}
