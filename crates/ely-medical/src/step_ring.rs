//! 0913 StepRing: today's steps: a ring filling toward the goal, the count in digit cells, and distance, active minutes and floors on a strip. (compose 3d84b62d)

use ely_nsh_base::{CounterVariant, PanelVariant, ProgressRingVariant, Size, StackVariant, counter, kpi_strip, panel, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StepRing`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StepRingProps {
    /// Steps today.
    #[prop(default)]
    pub steps: Prop<u32>,
    /// The daily goal.
    #[prop(default)]
    pub goal: Prop<u32>,
    /// Distance, active minutes, floors.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Ticks or segments.
    #[prop(default)]
    pub variant: Prop<StepRingVariant>,
    /// The ring's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`StepRing`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StepRingVariant {
    /// A ticked ring.
    #[default]
    Ticks,
    /// A segmented ring.
    Segments,
}

/// today's steps: a ring filling toward the goal, the count in digit cells, and distance, active minutes and floors on a strip.
#[component]
pub fn StepRing(props: StepRingProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let share = move || if props.goal.get() == 0 { 0.0 } else { (props.steps.get() as f64 / props.goal.get() as f64 * 100.0).min(100.0) };
            panel().title(copy::SK_TITLE()).meta(Prop::bind(move || SharedString::from(copy::SK_GOAL_OF().replace("{n}", &props.goal.get().to_string())))).variant(PanelVariant::Inset)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            progress_ring().label(copy::SK_RING()).value(Prop::bind(share)).format(copy::SK_PERCENT()).size(props.size)
                                .variant(Prop::bind(move || match props.variant.get() { StepRingVariant::Ticks => ProgressRingVariant::Ticks, StepRingVariant::Segments => ProgressRingVariant::Segments }))
                        )
                        .child(
                            counter().label(copy::SK_STEPS()).value(props.steps).places(5).variant(CounterVariant::Cells)
                        )
                )
                .child(
                    kpi_strip().label(copy::SK_MORE()).items(split(copy::SK_FIELDS())).values(props.values)
                )
        })
    })
}
