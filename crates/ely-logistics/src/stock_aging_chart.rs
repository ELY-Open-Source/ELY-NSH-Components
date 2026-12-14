//! 0751 StockAgingChart: how long stock has sat: each warehouse's units split into age bands as bars, with the units past ninety days as a number. (compose ad5a89da)

use ely_nsh_base::{BarChartVariant, Size, StackVariant, bar_chart, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StockAgingChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StockAgingChartProps {
    /// The warehouses.
    #[prop(default)]
    pub warehouses: Prop<Vec<SharedString>>,
    /// Units per age band, one row per band, one value per warehouse.
    #[prop(default)]
    pub bands: Prop<Vec<Vec<f64>>>,
    /// Stacked or grouped bars.
    #[prop(default)]
    pub variant: Prop<StockAgingChartVariant>,
}

/// The looks of [`StockAgingChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StockAgingChartVariant {
    /// Stacked bars.
    #[default]
    Stacked,
    /// Grouped bars.
    Grouped,
}

/// how long stock has sat: each warehouse's units split into age bands as bars, with the units past ninety days as a number.
#[component]
pub fn StockAgingChart(props: StockAgingChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let old = move || props.bands.with(|b| b.last().map(|r| r.iter().sum::<f64>()).unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    number_display().label(copy::AG_OLD()).value(Prop::bind(old)).decimals(0).unit(copy::AG_UNIT()).size(Size::Large)
                )
                .child(
                    bar_chart().label(copy::AG_CHART()).series(split(copy::AG_BANDS())).values(props.bands).categories(props.warehouses).unit(copy::AG_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { StockAgingChartVariant::Stacked => BarChartVariant::Stacked, StockAgingChartVariant::Grouped => BarChartVariant::Grouped }))
                )
        })
    })
}
