//! 0828 HealthGoalCard: a health goal and how far along it is: a ring filling toward the target, today's figure against it, the streak of days kept, and a key to log progress. (compose 7c58d73b)

use ely_nsh_base::{CardVariant, ProgressRingVariant, Size, StackVariant, card, number_display, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HealthGoalCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HealthGoalCardProps {
    /// The goal.
    #[prop(default)]
    pub goal: Prop<SharedString>,
    /// Today's figure.
    #[prop(default)]
    pub value: Prop<f64>,
    /// The target.
    #[prop(default)]
    pub target: Prop<f64>,
    /// The unit.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// Days kept in a row.
    #[prop(default)]
    pub streak: Prop<u32>,
    /// Tick or segment ring.
    #[prop(default)]
    pub variant: Prop<HealthGoalCardVariant>,
    /// The ring's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`HealthGoalCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HealthGoalCardVariant {
    /// A tick ring.
    #[default]
    Ticks,
    /// A segment ring.
    Segments,
}

/// What a [`HealthGoalCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HealthGoalCardEvent {
    /// Logging progress was asked for.
    Log,
}

/// a health goal and how far along it is: a ring filling toward the target, today's figure against it, the streak of days kept, and a key to log progress.
#[component]
pub fn HealthGoalCard(props: HealthGoalCardProps, cx: Scope<HealthGoalCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let streak = move || SharedString::from(copy::HG_STREAK().replace("{n}", &props.streak.get().to_string()));
            card().title(props.goal).meta(Prop::bind(streak)).action(copy::HG_LOG()).variant(CardVariant::Outline).on_action(move || cx.emit(HealthGoalCardEvent::Log))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            progress_ring().label(copy::HG_RING()).value(Prop::bind(move || { let t = props.target.get(); if t > 0.0 { (props.value.get() / t * 100.0).min(100.0) } else { 0.0 } })).format(copy::HG_PERCENT()).size(props.size)
                                .variant(Prop::bind(move || match props.variant.get() { HealthGoalCardVariant::Ticks => ProgressRingVariant::Ticks, HealthGoalCardVariant::Segments => ProgressRingVariant::Segments }))
                        )
                        .child(
                            number_display().label(copy::HG_TODAY()).value(props.value).unit(props.unit)
                        )
                        .child(
                            number_display().label(copy::HG_TARGET()).value(props.target).unit(props.unit)
                        )
                )
        })
    })
}
