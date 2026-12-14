//! 0401 AllocationDonut: holdings by weight as a donut, the total in the middle and a legend that hides slices. (compose b5d59089)

use ely_nsh_base::{ChartLegendVariant, PanelVariant, PieChartVariant, chart_legend, panel, pie_chart};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AllocationDonut`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AllocationDonutProps {
    /// Holding or class names.
    #[prop(default)]
    pub slices: Prop<Vec<SharedString>>,
    /// Weights.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// The total, as the caller writes it.
    #[prop(default)]
    pub total: Prop<SharedString>,
    /// Donut or pie.
    #[prop(default)]
    pub variant: Prop<AllocationDonutVariant>,
}

/// The looks of [`AllocationDonut`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AllocationDonutVariant {
    /// A ring with the total inside.
    #[default]
    Donut,
    /// A full pie.
    Pie,
}

/// holdings by weight as a donut, the total in the middle and a legend that hides slices.
#[component]
pub fn AllocationDonut(props: AllocationDonutProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::AD_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    pie_chart().label(copy::AD_TITLE()).slices(props.slices).values(props.values).unit(copy::AD_UNIT()).total(props.total)
                        .variant(Prop::bind(move || match props.variant.get() { AllocationDonutVariant::Donut => PieChartVariant::Donut, AllocationDonutVariant::Pie => PieChartVariant::Pie }))
                )
                .child(
                    chart_legend().label(copy::AD_LEGEND()).items(props.slices).hidden(copy::AD_HIDDEN()).variant(ChartLegendVariant::Column)
                )
        })
    })
}
