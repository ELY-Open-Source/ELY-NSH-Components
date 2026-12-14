//! 1484 BitrateGraph: the bitrate over the last minutes as a trace, with the rate now against the target. (compose dd463052)

use ely_nsh_base::{LineChartVariant, NumberDisplayVariant, Size, StackVariant, line_chart, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BitrateGraph`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BitrateGraphProps {
    /// The bitrate each tick, in kbps.
    #[prop(default)]
    pub rates: Prop<Vec<f64>>,
    /// The tick names along the bottom.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The target bitrate in kbps.
    #[prop(default)]
    pub target: Prop<f64>,
    /// A line or area.
    #[prop(default)]
    pub variant: Prop<BitrateGraphVariant>,
}

/// The looks of [`BitrateGraph`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BitrateGraphVariant {
    /// A line.
    #[default]
    Line,
    /// An area.
    Area,
}

/// the bitrate over the last minutes as a trace, with the rate now against the target.
#[component]
pub fn BitrateGraph(props: BitrateGraphProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::BR_NOW()).value(Prop::bind(move || props.rates.with(|r| r.last().copied().unwrap_or(0.0)))).decimals(0).unit(copy::BR_UNIT()).variant(NumberDisplayVariant::Plain)
                        )
                        .child(
                            number_display().label(copy::BR_TARGET()).value(props.target).decimals(0).unit(copy::BR_UNIT()).variant(NumberDisplayVariant::Plain).size(Size::Small)
                        )
                )
                .child(
                    line_chart().label(copy::BR_CHART()).series(Prop::bind(move || vec![SharedString::from(copy::BR_SERIES())])).values(Prop::bind(move || vec![props.rates.get()])).ticks(props.ticks).unit(copy::BR_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { BitrateGraphVariant::Line => LineChartVariant::Line, BitrateGraphVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
