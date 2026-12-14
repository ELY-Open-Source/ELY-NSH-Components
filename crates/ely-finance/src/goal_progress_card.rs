//! 0417 GoalProgressCard: a savings goal: saved against target on a ring, the date it is on track for and the monthly amount that would close the gap. (compose b5d59089)

use ely_nsh_base::{ButtonVariant, CardVariant, DescriptionListVariant, ProgressRingVariant, StackVariant, button, card, description_list, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GoalProgressCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GoalProgressCardProps {
    /// The goal's name.
    #[prop(default)]
    pub goal: Prop<SharedString>,
    /// Saved so far.
    #[prop(default)]
    pub saved: Prop<f64>,
    /// The target amount.
    #[prop(default)]
    pub target: Prop<f64>,
    /// Target date, projected date and monthly needed, as the caller writes them.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Ticks or segment ring.
    #[prop(default)]
    pub variant: Prop<GoalProgressCardVariant>,
}

/// The looks of [`GoalProgressCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GoalProgressCardVariant {
    /// A ticked ring.
    #[default]
    Ticks,
    /// A segmented ring.
    Segments,
}

/// What a [`GoalProgressCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GoalProgressCardEvent {
    /// A contribution was asked for.
    Contribute,
}

/// a savings goal: saved against target on a ring, the date it is on track for and the monthly amount that would close the gap.
#[component]
pub fn GoalProgressCard(props: GoalProgressCardProps, cx: Scope<GoalProgressCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let share = move || if props.target.get() > 0.0 { (props.saved.get() / props.target.get()).min(1.0) } else { 0.0 };
            card().title(props.goal).meta(copy::GP_TITLE()).variant(CardVariant::Outline)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            progress_ring().label(copy::GP_PROGRESS()).value(Prop::bind(share)).format(copy::GP_FORMAT())
                                .variant(Prop::bind(move || match props.variant.get() { GoalProgressCardVariant::Ticks => ProgressRingVariant::Ticks, GoalProgressCardVariant::Segments => ProgressRingVariant::Segments }))
                        )
                        .child(
                            description_list().title(copy::GP_PLAN()).terms(ely_nsh_base::copy::parts(copy::GP_TERMS()).into_iter().map(SharedString::from).collect::<Vec<_>>()).details(props.terms).variant(DescriptionListVariant::Rows)
                        )
                )
                .child(
                    button().label(copy::GP_CONTRIBUTE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(GoalProgressCardEvent::Contribute))
                )
        })
    })
}
