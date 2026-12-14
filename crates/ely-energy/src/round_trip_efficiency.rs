//! 2351 RoundTripEfficiency: round-trip efficiency: this month's figure and its change, and the spread of daily efficiency month by month. (compose df1b3680)

use ely_nsh_base::{BoxPlotVariant, NumberDisplayVariant, Size, StackVariant, box_plot, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RoundTripEfficiency`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RoundTripEfficiencyProps {
    /// This month's efficiency, in percent.
    #[prop(default)]
    pub efficiency: Prop<f64>,
    /// The months.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// Each month's daily efficiencies.
    #[prop(default)]
    pub daily: Prop<Vec<Vec<f64>>>,
    /// Boxes or points.
    #[prop(default)]
    pub variant: Prop<RoundTripEfficiencyVariant>,
}

/// The looks of [`RoundTripEfficiency`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RoundTripEfficiencyVariant {
    /// Boxes.
    #[default]
    Box,
    /// Points.
    Points,
}

/// round-trip efficiency: this month's figure and its change, and the spread of daily efficiency month by month.
#[component]
pub fn RoundTripEfficiency(props: RoundTripEfficiencyProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    number_display().value(props.efficiency).decimals(1).label(copy::RT_MONTH()).unit(copy::RT_PERCENT()).variant(NumberDisplayVariant::Plain).size(Size::Large)
                )
                .child(
                    box_plot().label(copy::RT_TITLE()).groups(props.months).values(props.daily).unit(copy::RT_PERCENT())
                        .variant(Prop::bind(move || match props.variant.get() { RoundTripEfficiencyVariant::Box => BoxPlotVariant::Box, RoundTripEfficiencyVariant::Points => BoxPlotVariant::Points }))
                )
        })
    })
}
