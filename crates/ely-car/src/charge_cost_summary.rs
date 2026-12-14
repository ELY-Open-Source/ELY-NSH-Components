//! 1700 ChargeCostSummary: what charging cost this period: the total against last period, and the share at home, public and fast chargers. (compose eaaaed5c)

use ely_nsh_base::{PieChartVariant, StackVariant, StatCardVariant, pie_chart, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChargeCostSummary`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChargeCostSummaryProps {
    /// The total, as shown.
    #[prop(default)]
    pub total: Prop<SharedString>,
    /// The change against last period, signed.
    #[prop(default)]
    pub delta: Prop<SharedString>,
    /// The cost at home, public and fast chargers.
    #[prop(default)]
    pub costs: Prop<Vec<f64>>,
    /// A pie or donut.
    #[prop(default)]
    pub variant: Prop<ChargeCostSummaryVariant>,
}

/// The looks of [`ChargeCostSummary`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChargeCostSummaryVariant {
    /// A pie.
    #[default]
    Pie,
    /// A donut.
    Donut,
}

/// what charging cost this period: the total against last period, and the share at home, public and fast chargers.
#[component]
pub fn ChargeCostSummary(props: ChargeCostSummaryProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    stat_card().label(copy::CE_LABEL()).value(props.total).delta(props.delta).up(copy::CE_UP()).down(copy::CE_DOWN()).period(copy::CE_PERIOD()).variant(StatCardVariant::Plate)
                )
                .child(
                    pie_chart().label(copy::CE_SPLIT()).slices(split(copy::CE_PLACES())).values(props.costs).unit(copy::CE_UNIT()).total(props.total)
                        .variant(Prop::bind(move || match props.variant.get() { ChargeCostSummaryVariant::Pie => PieChartVariant::Pie, ChargeCostSummaryVariant::Donut => PieChartVariant::Donut }))
                )
        })
    })
}
