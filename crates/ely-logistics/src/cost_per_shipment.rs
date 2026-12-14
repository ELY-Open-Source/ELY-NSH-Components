//! 0799 CostPerShipment: what a shipment costs: the average now and its change, and each month's cost split into linehaul, fuel, handling and accessorials as stacked bars. (compose ad5a89da)

use ely_nsh_base::{BarChartVariant, StackVariant, StatCardVariant, bar_chart, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CostPerShipment`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CostPerShipmentProps {
    /// The months.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// Each part's cost per month: linehaul, fuel, handling, accessorials.
    #[prop(default)]
    pub parts: Prop<Vec<Vec<f64>>>,
    /// The average cost now, with currency.
    #[prop(default)]
    pub average: Prop<SharedString>,
    /// The change against last month, signed.
    #[prop(default)]
    pub change: Prop<SharedString>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Stacked or grouped bars.
    #[prop(default)]
    pub variant: Prop<CostPerShipmentVariant>,
}

/// The looks of [`CostPerShipment`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CostPerShipmentVariant {
    /// Stacked bars.
    #[default]
    Stacked,
    /// Grouped bars.
    Grouped,
}

/// what a shipment costs: the average now and its change, and each month's cost split into linehaul, fuel, handling and accessorials as stacked bars.
#[component]
pub fn CostPerShipment(props: CostPerShipmentProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::CP_AVERAGE()).value(props.average).delta(props.change).up(copy::CP_UP()).down(copy::CP_DOWN()).period(copy::CP_PERIOD()).variant(StatCardVariant::Plate)
                )
                .child(
                    bar_chart().label(copy::CP_CHART()).series(split(copy::CP_PARTS())).values(props.parts).categories(props.months).unit(props.currency)
                        .variant(Prop::bind(move || match props.variant.get() { CostPerShipmentVariant::Stacked => BarChartVariant::Stacked, CostPerShipmentVariant::Grouped => BarChartVariant::Grouped }))
                )
        })
    })
}
