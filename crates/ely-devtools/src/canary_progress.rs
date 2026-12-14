//! 1191 CanaryProgress: a canary release under watch: the traffic steps with the one reached, the share on the canary now, its error rate beside the baseline's, and keys to promote or abort. (compose 849b3d11)

use ely_nsh_base::{ButtonVariant, ProgressBarVariant, Size, StackVariant, StepIndicatorVariant, button, kpi_strip, progress_bar, stack, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CanaryProgress`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CanaryProgressProps {
    /// The traffic steps, as shares.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// The step reached.
    #[prop(default)]
    pub reached: Prop<u32>,
    /// Traffic on the canary now, in percent.
    #[prop(default)]
    pub share: Prop<f64>,
    /// Canary error rate, then baseline error rate, in percent.
    #[prop(default)]
    pub errors: Prop<Vec<f64>>,
    /// Stops or numbered steps.
    #[prop(default)]
    pub variant: Prop<CanaryProgressVariant>,
}

/// The looks of [`CanaryProgress`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CanaryProgressVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered.
    Numbered,
}

/// What a [`CanaryProgress`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CanaryProgressEvent {
    /// The canary was promoted.
    Promote,
    /// The canary was aborted.
    Abort,
}

/// a canary release under watch: the traffic steps with the one reached, the share on the canary now, its error rate beside the baseline's, and keys to promote or abort.
#[component]
pub fn CanaryProgress(props: CanaryProgressProps, cx: Scope<CanaryProgressEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rate = move |i: usize| SharedString::from(format!("{:.2}%", props.errors.with(|e| e.get(i).copied().unwrap_or(0.0))));
            stack().variant(StackVariant::Column)
                .child(
                    step_indicator().items(props.steps).value(props.reached).step_label(copy::CY_STEP()).complete(copy::CY_COMPLETE()).current(copy::CY_CURRENT()).upcoming(copy::CY_UPCOMING()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { CanaryProgressVariant::Stops => StepIndicatorVariant::Stops, CanaryProgressVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    progress_bar().label(copy::CY_TRAFFIC()).value(props.share).format(copy::CY_FORMAT()).variant(ProgressBarVariant::Cells)
                )
                .child(
                    kpi_strip().label(copy::CY_ERRORS()).items(split(copy::CY_SIDES())).values(Prop::bind(move || vec![rate(0), rate(1)]))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::CY_ABORT()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(CanaryProgressEvent::Abort))
                        )
                        .child(
                            button().label(copy::CY_PROMOTE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(CanaryProgressEvent::Promote))
                        )
                )
        })
    })
}
