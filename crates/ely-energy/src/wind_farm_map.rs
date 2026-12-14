//! 2324 WindFarmMap: the wind farm laid out: each turbine at its place sized by output, coloured by state, with a legend to hide a state. (compose df1b3680)

use ely_nsh_base::{ChartLegendEvent, ChartLegendVariant, HeadingVariant, ScatterChartVariant, StackVariant, chart_legend, heading, scatter_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WindFarmMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WindFarmMapProps {
    /// Each turbine: state, east, north and output.
    #[prop(default)]
    pub turbines: Prop<Vec<Vec<f64>>>,
    /// Dots or bubbles.
    #[prop(default)]
    pub variant: Prop<WindFarmMapVariant>,
}

/// The looks of [`WindFarmMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WindFarmMapVariant {
    /// Dots.
    #[default]
    Scatter,
    /// Bubbles.
    Bubble,
}

/// the wind farm laid out: each turbine at its place sized by output, coloured by state, with a legend to hide a state.
#[component]
pub fn WindFarmMap(props: WindFarmMapProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let hidden = signal(Vec::<u32>::new());
            let shown = move || props.turbines.with(|t| t.iter().filter(|p| !hidden.with(|h| h.contains(&(p.first().copied().unwrap_or(0.0) as u32)))).cloned().collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::WF_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    scatter_chart().label(copy::WF_MAP()).series(split(copy::WF_STATES())).points(Prop::bind(shown)).units(split(copy::WF_UNITS()))
                        .variant(Prop::bind(move || match props.variant.get() { WindFarmMapVariant::Scatter => ScatterChartVariant::Scatter, WindFarmMapVariant::Bubble => ScatterChartVariant::Bubble }))
                )
                .child(
                    chart_legend().label(copy::WF_LEGEND()).items(split(copy::WF_STATES())).hidden(copy::WF_HIDDEN()).variant(ChartLegendVariant::Row)
                        .on_toggle(move |e: &ChartLegendEvent| { let ChartLegendEvent::Toggle(i, off) = e; hidden.update(|h| { h.retain(|x| x != i); if *off { h.push(*i) } }) })
                )
        })
    })
}
