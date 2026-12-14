//! 2367 ImbalanceCost: imbalance charges: the cost this month and its change, the long and short volumes each day, and the imbalance prices. (compose df1b3680)

use ely_nsh_base::{BarChartVariant, DescriptionListVariant, StackVariant, StatCardVariant, bar_chart, description_list, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ImbalanceCost`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ImbalanceCostProps {
    /// The imbalance cost this month.
    #[prop(default)]
    pub cost: Prop<SharedString>,
    /// The change from last month.
    #[prop(default)]
    pub delta: Prop<SharedString>,
    /// The days.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Long and short volumes, one value per day.
    #[prop(default)]
    pub volumes: Prop<Vec<Vec<f64>>>,
    /// The long and short imbalance prices.
    #[prop(default)]
    pub prices: Prop<Vec<SharedString>>,
    /// Ink or a plate.
    #[prop(default)]
    pub variant: Prop<ImbalanceCostVariant>,
}

/// The looks of [`ImbalanceCost`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ImbalanceCostVariant {
    /// Ink.
    #[default]
    Ink,
    /// A plate.
    Plate,
}

/// imbalance charges: the cost this month and its change, the long and short volumes each day, and the imbalance prices.
#[component]
pub fn ImbalanceCost(props: ImbalanceCostProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::IM_COST()).value(props.cost).delta(props.delta).up(copy::IM_UP()).down(copy::IM_DOWN()).period(copy::IM_PERIOD())
                        .variant(Prop::bind(move || match props.variant.get() { ImbalanceCostVariant::Ink => StatCardVariant::Ink, ImbalanceCostVariant::Plate => StatCardVariant::Plate }))
                )
                .child(
                    bar_chart().label(copy::IM_TITLE()).series(split(copy::IM_SERIES())).values(props.volumes).categories(props.days).unit(copy::IM_MWH()).variant(BarChartVariant::Grouped)
                )
                .child(
                    description_list().title(copy::IM_PRICES()).terms(split(copy::IM_TERMS())).details(props.prices).variant(DescriptionListVariant::Cells)
                )
        })
    })
}
