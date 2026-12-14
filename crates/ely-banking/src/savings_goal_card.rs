//! 0483 SavingsGoalCard: a savings goal: a ring of how far along, saved over target in a window, the date it is due, money added with the card's key. (compose 4b766c6f)

use ely_nsh_base::{CardVariant, MonoReadoutVariant, ProgressRingVariant, Size, card, mono_readout, progress_ring};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SavingsGoalCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SavingsGoalCardProps {
    /// The goal's name.
    #[prop(default)]
    pub goal: Prop<SharedString>,
    /// Saved so far.
    #[prop(default)]
    pub saved: Prop<f64>,
    /// The target.
    #[prop(default)]
    pub target: Prop<f64>,
    /// The due date, as the caller writes it.
    #[prop(default)]
    pub due: Prop<SharedString>,
    /// Ticked or segmented ring.
    #[prop(default)]
    pub variant: Prop<SavingsGoalCardVariant>,
    /// The ring's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`SavingsGoalCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SavingsGoalCardVariant {
    /// A ticked ring.
    #[default]
    Ticks,
    /// A segmented ring.
    Segments,
}

/// What a [`SavingsGoalCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SavingsGoalCardEvent {
    /// Adding money was asked for.
    Add,
}

/// a savings goal: a ring of how far along, saved over target in a window, the date it is due, money added with the card's key.
#[component]
pub fn SavingsGoalCard(props: SavingsGoalCardProps, cx: Scope<SavingsGoalCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(props.goal).meta(props.due).action(copy::SG_ADD()).variant(CardVariant::Outline)
                .on_action(move || cx.emit(SavingsGoalCardEvent::Add))
                .child(
                    progress_ring().label(copy::SG_PROGRESS()).format(copy::SG_PERCENT()).size(props.size)
                        .value(Prop::bind(move || if props.target.get() > 0.0 { (props.saved.get() / props.target.get() * 100.0).min(100.0) } else { 0.0 }))
                        .variant(Prop::bind(move || match props.variant.get() { SavingsGoalCardVariant::Ticks => ProgressRingVariant::Ticks, SavingsGoalCardVariant::Segments => ProgressRingVariant::Segments }))
                )
                .child(
                    mono_readout().label(copy::SG_SAVED()).variant(MonoReadoutVariant::Frame).places(14)
                        .value(Prop::bind(move || SharedString::from(format!("{:.0}/{:.0}", props.saved.get(), props.target.get()))))
                )
        })
    })
}
