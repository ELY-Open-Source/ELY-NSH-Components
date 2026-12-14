//! 2393 NeighborCompare: against the neighbours: a lamp while this home uses more than average, its use against average and efficient homes, and use month by month. (compose df1b3680)

use ely_nsh_base::{BarChartVariant, DescriptionListVariant, HeadingVariant, LedIndicatorVariant, StackVariant, bar_chart, description_list, heading, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NeighborCompare`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NeighborCompareProps {
    /// This home, average homes and efficient homes this month.
    #[prop(default)]
    pub usage: Prop<Vec<SharedString>>,
    /// Uses more than average.
    #[prop(default)]
    pub lit: Prop<bool>,
    /// The months.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// This home, average and efficient, one value per month.
    #[prop(default)]
    pub history: Prop<Vec<Vec<f64>>>,
    /// Grouped or stacked.
    #[prop(default)]
    pub variant: Prop<NeighborCompareVariant>,
}

/// The looks of [`NeighborCompare`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NeighborCompareVariant {
    /// Grouped.
    #[default]
    Grouped,
    /// Stacked.
    Stacked,
}

/// against the neighbours: a lamp while this home uses more than average, its use against average and efficient homes, and use month by month.
#[component]
pub fn NeighborCompare(props: NeighborCompareProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::NC_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    led_indicator().label(copy::NC_STATE()).lit(props.lit).on(copy::NC_MORE()).off(copy::NC_LESS()).variant(LedIndicatorVariant::Accent)
                )
                .child(
                    description_list().terms(split(copy::NC_TERMS())).details(props.usage).variant(DescriptionListVariant::Cells)
                )
                .child(
                    bar_chart().label(copy::NC_HISTORY()).series(split(copy::NC_TERMS())).values(props.history).categories(props.months).unit(copy::NC_KWH())
                        .variant(Prop::bind(move || match props.variant.get() { NeighborCompareVariant::Grouped => BarChartVariant::Grouped, NeighborCompareVariant::Stacked => BarChartVariant::Stacked }))
                )
        })
    })
}
