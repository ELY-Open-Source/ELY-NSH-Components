//! 0452 CounterpartyRiskCard: a counterparty: its credit on a gauge, exposure against limit and collateral listed, its CDS spread over a month. (compose b5d59089)

use ely_nsh_base::{CardVariant, DescriptionListVariant, GaugeChartVariant, Size, StackVariant, card, description_list, gauge_chart, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CounterpartyRiskCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CounterpartyRiskCardProps {
    /// The counterparty.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Credit score, 0 to 100.
    #[prop(default)]
    pub score: Prop<f64>,
    /// Rating, exposure, limit and collateral, as the caller writes them.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// CDS spread over a month.
    #[prop(default)]
    pub spread: Prop<Vec<f64>>,
    /// Outline or ink card.
    #[prop(default)]
    pub variant: Prop<CounterpartyRiskCardVariant>,
}

/// The looks of [`CounterpartyRiskCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CounterpartyRiskCardVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// An inverted card.
    Ink,
}

/// a counterparty: its credit on a gauge, exposure against limit and collateral listed, its CDS spread over a month.
#[component]
pub fn CounterpartyRiskCard(props: CounterpartyRiskCardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(props.name).meta(copy::CR_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { CounterpartyRiskCardVariant::Outline => CardVariant::Outline, CounterpartyRiskCardVariant::Ink => CardVariant::Ink }))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            gauge_chart().label(copy::CR_SCORE()).value(props.score).max(100.0).unit(copy::CR_UNIT()).marks(ely_nsh_base::copy::parts(copy::CR_MARKS()).into_iter().map(SharedString::from).collect::<Vec<_>>()).variant(GaugeChartVariant::Arc).size(Size::Small)
                        )
                        .child(
                            description_list().title(copy::CR_TERMS()).terms(ely_nsh_base::copy::parts(copy::CR_TERM_NAMES()).into_iter().map(SharedString::from).collect::<Vec<_>>()).details(props.terms).variant(DescriptionListVariant::Rows)
                        )
                )
                .child(
                    sparkline().label(copy::CR_SPREAD()).values(props.spread).unit(copy::CR_BP())
                )
        })
    })
}
