//! 1558 EnergyFlow: where power flows now: solar, the grid and the battery into the home and the car, with the grid import and export below. (compose 7fde77d6)

use ely_nsh_base::{SankeyChartVariant, StackVariant, StatusBarVariant, sankey_chart, stack, status_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EnergyFlow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EnergyFlowProps {
    /// The flows: source, target and kW, the nodes in the order solar, grid, battery, home, car.
    #[prop(default)]
    pub links: Prop<Vec<Vec<f64>>>,
    /// The grid import and export, as shown.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// A flow or ruled chart.
    #[prop(default)]
    pub variant: Prop<EnergyFlowVariant>,
}

/// The looks of [`EnergyFlow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EnergyFlowVariant {
    /// A flow.
    #[default]
    Flow,
    /// Ruled.
    Ruled,
}

/// where power flows now: solar, the grid and the battery into the home and the car, with the grid import and export below.
#[component]
pub fn EnergyFlow(props: EnergyFlowProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    sankey_chart().label(copy::EF_LABEL()).nodes(split(copy::EF_NODES())).links(props.links).unit(copy::EF_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { EnergyFlowVariant::Flow => SankeyChartVariant::Flow, EnergyFlowVariant::Ruled => SankeyChartVariant::Ruled }))
                )
                .child(
                    status_bar().label(copy::EF_GRID()).items(split(copy::EF_ITEMS())).values(props.values).variant(StatusBarVariant::Bar)
                )
        })
    })
}
