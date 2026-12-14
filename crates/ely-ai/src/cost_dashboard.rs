//! 2622 CostDashboard: what AI costs: spend this month with its change and trend, and the spend split by model in tiles. (compose 56501100)

use ely_nsh_base::{StackVariant, StatCardVariant, TreemapVariant, stack, stat_card, treemap};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CostDashboard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CostDashboardProps {
    /// Spend this month.
    #[prop(default)]
    pub spend: Prop<SharedString>,
    /// The change from last month.
    #[prop(default)]
    pub delta: Prop<SharedString>,
    /// Spend each day.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// The models.
    #[prop(default)]
    pub models: Prop<Vec<SharedString>>,
    /// Spend on each model.
    #[prop(default)]
    pub costs: Prop<Vec<f64>>,
    /// A plate or ink.
    #[prop(default)]
    pub variant: Prop<CostDashboardVariant>,
}

/// The looks of [`CostDashboard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CostDashboardVariant {
    /// A plate.
    #[default]
    Plate,
    /// Ink.
    Ink,
}

/// what AI costs: spend this month with its change and trend, and the spend split by model in tiles.
#[component]
pub fn CostDashboard(props: CostDashboardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::CD_SPEND()).value(props.spend).delta(props.delta).up(copy::CD_UP()).down(copy::CD_DOWN()).period(copy::CD_PERIOD()).trend(props.trend)
                        .variant(Prop::bind(move || match props.variant.get() { CostDashboardVariant::Plate => StatCardVariant::Plate, CostDashboardVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    treemap().label(copy::CD_BY_MODEL()).items(props.models).values(props.costs).unit(copy::CD_UNIT()).variant(TreemapVariant::Tiles)
                )
        })
    })
}
