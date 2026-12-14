//! 2395 ProductionCurve: well production: cumulative oil, gas and water, and the daily rates of each over time. (compose df1b3680)

use ely_nsh_base::{DescriptionListVariant, LineChartVariant, StackVariant, description_list, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProductionCurve`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProductionCurveProps {
    /// Cumulative oil, gas and water.
    #[prop(default)]
    pub totals: Prop<Vec<SharedString>>,
    /// The days.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Oil, gas and water rates, one value per day.
    #[prop(default)]
    pub rates: Prop<Vec<Vec<f64>>>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<ProductionCurveVariant>,
}

/// The looks of [`ProductionCurve`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProductionCurveVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// well production: cumulative oil, gas and water, and the daily rates of each over time.
#[component]
pub fn ProductionCurve(props: ProductionCurveProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    description_list().title(copy::PD_TOTALS()).terms(split(copy::PD_SERIES())).details(props.totals).variant(DescriptionListVariant::Cells)
                )
                .child(
                    line_chart().label(copy::PD_TITLE()).series(split(copy::PD_SERIES())).values(props.rates).ticks(props.days).unit(copy::PD_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { ProductionCurveVariant::Line => LineChartVariant::Line, ProductionCurveVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
