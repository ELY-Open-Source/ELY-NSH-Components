//! 2330 AvailabilityChart: plant availability: the share available this month on a bar of lamps, and the hours available, curtailed and down each day. (compose df1b3680)

use ely_nsh_base::{BarChartVariant, LedBarVariant, StackVariant, bar_chart, led_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AvailabilityChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AvailabilityChartProps {
    /// The share available this month, 0 to 1.
    #[prop(default)]
    pub availability: Prop<f32>,
    /// The days.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Hours available, curtailed and down, one value per day.
    #[prop(default)]
    pub hours: Prop<Vec<Vec<f64>>>,
    /// Blocks or dots.
    #[prop(default)]
    pub variant: Prop<AvailabilityChartVariant>,
}

/// The looks of [`AvailabilityChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AvailabilityChartVariant {
    /// Blocks.
    #[default]
    Block,
    /// Dots.
    Dot,
}

/// plant availability: the share available this month on a bar of lamps, and the hours available, curtailed and down each day.
#[component]
pub fn AvailabilityChart(props: AvailabilityChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    led_bar().label(copy::AV_MONTH()).value(props.availability).readout(copy::AV_READOUT()).segments(20)
                        .variant(Prop::bind(move || match props.variant.get() { AvailabilityChartVariant::Block => LedBarVariant::Block, AvailabilityChartVariant::Dot => LedBarVariant::Dot }))
                )
                .child(
                    bar_chart().label(copy::AV_TITLE()).series(split(copy::AV_SERIES())).values(props.hours).categories(props.days).unit(copy::AV_HOURS()).variant(BarChartVariant::Stacked)
                )
        })
    })
}
