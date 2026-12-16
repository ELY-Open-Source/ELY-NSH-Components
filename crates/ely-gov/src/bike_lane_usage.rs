//! 2478 BikeLaneUsage: bike lane use: riders by hour on each lane, and each lane's total for the day in bars. (compose 5fb7f096)

use ely_nsh_base::{LineChartVariant, StackVariant, bar_chart, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BikeLaneUsage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BikeLaneUsageProps {
    /// The bike lanes.
    #[prop(default)]
    pub lanes: Prop<Vec<SharedString>>,
    /// Riders per hour, one list per lane.
    #[prop(default)]
    pub hourly: Prop<Vec<Vec<f64>>>,
    /// The hours.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<BikeLaneUsageVariant>,
}

/// The looks of [`BikeLaneUsage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BikeLaneUsageVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// bike lane use: riders by hour on each lane, and each lane's total for the day in bars.
#[component]
pub fn BikeLaneUsage(props: BikeLaneUsageProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    line_chart().label(copy::BL_HOURLY()).series(props.lanes).values(props.hourly).ticks(props.hours).unit(copy::BL_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { BikeLaneUsageVariant::Line => LineChartVariant::Line, BikeLaneUsageVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    bar_chart().label(copy::BL_TOTALS()).series(split(copy::BL_SERIES())).values(Prop::bind(move || vec![props.hourly.with(|h| h.iter().map(|l| l.iter().sum::<f64>()).collect::<Vec<_>>())])).categories(props.lanes).unit(copy::BL_UNIT())
                )
        })
    })
}
