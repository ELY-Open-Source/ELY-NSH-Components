//! 2596 FineTuneJob: a fine-tuning job: its stage from queued to done, how far training is, the training and validation loss by step, and a key to cancel it. (compose 20975926)

use ely_nsh_base::{ButtonVariant, LineChartVariant, ProgressBarVariant, Size, StackVariant, StepIndicatorVariant, button, line_chart, progress_bar, stack, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FineTuneJob`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FineTuneJobProps {
    /// 0 queued, 1 validating, 2 training, 3 done.
    #[prop(default)]
    pub stage: Prop<u32>,
    /// Training progress, 0 to 100.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// The training steps logged.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// Training loss at each step.
    #[prop(default)]
    pub train: Prop<Vec<f64>>,
    /// Validation loss at each step.
    #[prop(default)]
    pub valid: Prop<Vec<f64>>,
    /// A line or an area.
    #[prop(default)]
    pub variant: Prop<FineTuneJobVariant>,
}

/// The looks of [`FineTuneJob`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FineTuneJobVariant {
    /// A line.
    #[default]
    Line,
    /// An area.
    Area,
}

/// What a [`FineTuneJob`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FineTuneJobEvent {
    /// Cancel was pressed.
    Cancel,
}

/// a fine-tuning job: its stage from queued to done, how far training is, the training and validation loss by step, and a key to cancel it.
#[component]
pub fn FineTuneJob(props: FineTuneJobProps, cx: Scope<FineTuneJobEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    step_indicator().items(split(copy::FJ_STAGES())).value(props.stage).step_label(copy::FJ_STEP()).complete(copy::FJ_COMPLETE()).current(copy::FJ_CURRENT()).upcoming(copy::FJ_UPCOMING()).variant(StepIndicatorVariant::Stops)
                )
                .child(
                    progress_bar().label(copy::FJ_TRAINING()).value(props.progress).format(copy::FJ_PERCENT()).variant(ProgressBarVariant::Scan)
                )
                .child(
                    line_chart().label(copy::FJ_LOSS()).series(split(copy::FJ_SERIES())).ticks(props.steps).unit(copy::FJ_UNIT()).values(Prop::bind(move || vec![props.train.get(), props.valid.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { FineTuneJobVariant::Line => LineChartVariant::Line, FineTuneJobVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    button().label(copy::FJ_CANCEL()).variant(ButtonVariant::Outline).size(Size::Small).disabled(Prop::bind(move || props.stage.get() >= 3)).on_press(move || cx.emit(FineTuneJobEvent::Cancel))
                )
        })
    })
}
