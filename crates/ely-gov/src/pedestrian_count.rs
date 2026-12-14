//! 2479 PedestrianCount: people crossing at a counting point: today's count, a trace of the last hours, and the peak and average. (compose 13cd6e1b)

use ely_nsh_base::{CardVariant, CounterVariant, DescriptionListVariant, Size, SparklineVariant, card, counter, description_list, sparkline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PedestrianCount`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PedestrianCountProps {
    /// The counting point.
    #[prop(default)]
    pub place: Prop<SharedString>,
    /// People counted today.
    #[prop(default)]
    pub today: Prop<u32>,
    /// People per 15 minutes, oldest first.
    #[prop(default)]
    pub counts: Prop<Vec<f64>>,
    /// The peak time and the average.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// Cells or ink digits.
    #[prop(default)]
    pub variant: Prop<PedestrianCountVariant>,
}

/// The looks of [`PedestrianCount`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PedestrianCountVariant {
    /// Cells.
    #[default]
    Cells,
    /// Ink.
    Ink,
}

/// people crossing at a counting point: today's count, a trace of the last hours, and the peak and average.
#[component]
pub fn PedestrianCount(props: PedestrianCountProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.place).meta(copy::PC_META()).variant(CardVariant::Outline)
                .child(
                    counter().label(copy::PC_TODAY()).value(props.today).places(6)
                        .variant(Prop::bind(move || match props.variant.get() { PedestrianCountVariant::Cells => CounterVariant::Cells, PedestrianCountVariant::Ink => CounterVariant::Ink }))
                )
                .child(
                    sparkline().label(copy::PC_TRACE()).values(props.counts).unit(copy::PC_UNIT()).variant(SparklineVariant::Bars).size(Size::Large)
                )
                .child(
                    description_list().title(copy::PC_FACTS()).terms(split(copy::PC_TERMS())).details(props.facts).variant(DescriptionListVariant::Cells)
                )
        })
    })
}
