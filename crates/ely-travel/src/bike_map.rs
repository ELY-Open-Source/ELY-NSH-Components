//! 1767 BikeMap: bikes and docks around the user: views for bikes, e-bikes and docks with their counts, the points plotted, and a legend to hide a kind. (compose f117ead0)

use ely_nsh_base::{ChartLegendVariant, ScatterChartVariant, SegmentedNavVariant, StackVariant, chart_legend, scatter_chart, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BikeMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BikeMapProps {
    /// The bikes, docks and user: `[series, x, y, size]`, metres east and north.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// How many of each kind, as shown.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// The view shown.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// Dots or sized dots.
    #[prop(default)]
    pub variant: Prop<BikeMapVariant>,
}

/// The looks of [`BikeMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BikeMapVariant {
    /// Dots.
    #[default]
    Dots,
    /// Dots sized by bikes free.
    Sized,
}

/// What a [`BikeMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BikeMapEvent {
    /// Another view was picked.
    #[args(mode)]
    Mode(u32),
}

/// bikes and docks around the user: views for bikes, e-bikes and docks with their counts, the points plotted, and a legend to hide a kind.
#[component]
pub fn BikeMap(props: BikeMapProps, cx: Scope<BikeMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::BM_VIEWS()).items(split(copy::BM_KINDS())).counts(props.counts).current(props.mode).variant(SegmentedNavVariant::Strip)
                        .on_change(move |i: &u32| cx.emit(BikeMapEvent::Mode(*i)))
                )
                .child(
                    scatter_chart().label(copy::BM_MAP()).series(split(copy::BM_SERIES())).points(props.points).units(split(copy::BM_UNITS()))
                        .variant(Prop::bind(move || match props.variant.get() { BikeMapVariant::Dots => ScatterChartVariant::Scatter, BikeMapVariant::Sized => ScatterChartVariant::Bubble }))
                )
                .child(
                    chart_legend().label(copy::BM_LEGEND()).items(split(copy::BM_SERIES())).hidden(copy::BM_HIDDEN()).variant(ChartLegendVariant::Row)
                )
        })
    })
}
