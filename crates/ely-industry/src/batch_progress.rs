//! 2202 BatchProgress: a batch on its way: the batch number, its phases with the current one, the share done, and the time left. (compose 247baaca)

use ely_nsh_base::{CaptionVariant, ProgressBarVariant, Size, StackVariant, StepIndicatorVariant, caption, mono_readout, progress_bar, stack, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BatchProgress`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BatchProgressProps {
    /// The batch number.
    #[prop(default)]
    pub batch: Prop<SharedString>,
    /// Each phase.
    #[prop(default)]
    pub phases: Prop<Vec<SharedString>>,
    /// The current phase.
    #[prop(default)]
    pub phase: Prop<u32>,
    /// Done, 0 to 100 percent.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// Minutes left.
    #[prop(default)]
    pub minutes: Prop<u32>,
    /// Stops or numbered.
    #[prop(default)]
    pub variant: Prop<BatchProgressVariant>,
}

/// The looks of [`BatchProgress`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BatchProgressVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered.
    Numbered,
}

/// a batch on its way: the batch number, its phases with the current one, the share done, and the time left.
#[component]
pub fn BatchProgress(props: BatchProgressProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    mono_readout().label(copy::BP_BATCH()).value(props.batch).places(10u32).size(Size::Small)
                )
                .child(
                    step_indicator().items(props.phases).value(props.phase).step_label(copy::BP_STEP()).complete(copy::BP_COMPLETE()).current(copy::BP_CURRENT()).upcoming(copy::BP_UPCOMING())
                        .variant(Prop::bind(move || match props.variant.get() { BatchProgressVariant::Stops => StepIndicatorVariant::Stops, BatchProgressVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    progress_bar().label(copy::BP_DONE()).value(props.progress).format(copy::BP_PERCENT()).variant(ProgressBarVariant::Cells)
                )
                .child(
                    caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::BP_LEFT().replace("{n}", &props.minutes.get().to_string()))))
                )
        })
    })
}
