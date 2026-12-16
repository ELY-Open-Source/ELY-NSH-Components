//! 0936 ProgressTracker: how far a learner is through a course: the overall share on a ring, the module they are in on a step line, and each module's lessons done against its total as bars. (compose 06b0671c)

use ely_nsh_base::{BarChartVariant, ProgressRingVariant, StackVariant, StepIndicatorVariant, bar_chart, progress_ring, stack, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProgressTracker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProgressTrackerProps {
    /// The modules.
    #[prop(default)]
    pub modules: Prop<Vec<SharedString>>,
    /// Lessons done in each module.
    #[prop(default)]
    pub done: Prop<Vec<f64>>,
    /// Lessons in each module.
    #[prop(default)]
    pub totals: Prop<Vec<f64>>,
    /// Grouped or stacked bars.
    #[prop(default)]
    pub variant: Prop<ProgressTrackerVariant>,
}

/// The looks of [`ProgressTracker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProgressTrackerVariant {
    /// Grouped bars.
    #[default]
    Grouped,
    /// Stacked bars.
    Stacked,
}

/// how far a learner is through a course: the overall share on a ring, the module they are in on a step line, and each module's lessons done against its total as bars.
#[component]
pub fn ProgressTracker(props: ProgressTrackerProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let share = move || { let t: f64 = props.totals.with(|t| t.iter().sum()); if t > 0.0 { props.done.with(|d| d.iter().sum::<f64>()) / t * 100.0 } else { 0.0 } };
            let current = move || props.done.with(|d| props.totals.with(|t| d.iter().zip(t).position(|(a, b)| a < b).unwrap_or(d.len().saturating_sub(1)) as u32));
            let left = move || props.done.with(|d| props.totals.with(|t| t.iter().zip(d).map(|(a, b)| (a - b).max(0.0)).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            progress_ring().label(copy::PT_RING()).value(Prop::bind(share)).format(copy::PT_FORMAT()).variant(ProgressRingVariant::Ticks)
                        )
                        .child(
                            step_indicator().items(props.modules).value(Prop::bind(current)).step_label(copy::PT_STEP()).complete(copy::PT_COMPLETE()).current(copy::PT_CURRENT()).upcoming(copy::PT_UPCOMING()).variant(StepIndicatorVariant::Numbered)
                        )
                )
                .child(
                    bar_chart().label(copy::PT_CHART()).series(split(copy::PT_SERIES())).categories(props.modules).unit(copy::PT_UNIT())
                        .values(Prop::bind(move || vec![props.done.get(), left()]))
                        .variant(Prop::bind(move || match props.variant.get() { ProgressTrackerVariant::Grouped => BarChartVariant::Grouped, ProgressTrackerVariant::Stacked => BarChartVariant::Stacked }))
                )
        })
    })
}
