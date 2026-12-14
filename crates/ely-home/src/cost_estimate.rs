//! 1574 CostEstimate: this month's energy bill so far and where it is heading, against last month, split by fuel. (compose 7fde77d6)

use ely_nsh_base::{DescriptionListVariant, StackVariant, StatCardVariant, description_list, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CostEstimate`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CostEstimateProps {
    /// The estimate for the month, as shown.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The change against last month, signed.
    #[prop(default)]
    pub delta: Prop<SharedString>,
    /// The running cost each day, oldest first.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// The electricity, gas and standing charge, as shown.
    #[prop(default)]
    pub parts: Prop<Vec<SharedString>>,
    /// A plate or ink card.
    #[prop(default)]
    pub variant: Prop<CostEstimateVariant>,
}

/// The looks of [`CostEstimate`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CostEstimateVariant {
    /// A plate.
    #[default]
    Plate,
    /// Ink.
    Ink,
}

/// this month's energy bill so far and where it is heading, against last month, split by fuel.
#[component]
pub fn CostEstimate(props: CostEstimateProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::CE_LABEL()).value(props.value).delta(props.delta).up(copy::CE_UP()).down(copy::CE_DOWN()).period(copy::CE_PERIOD()).trend(props.trend)
                        .variant(Prop::bind(move || match props.variant.get() { CostEstimateVariant::Plate => StatCardVariant::Plate, CostEstimateVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    description_list().title(copy::CE_SPLIT()).terms(split(copy::CE_TERMS())).details(props.parts).variant(DescriptionListVariant::Rows)
                )
        })
    })
}
