//! 2470 TrafficFlowMap: the traffic flow map: the road detectors plotted by speed band, sized by speed or by volume, with the bands in a legend. (compose 5fb7f096)

use ely_nsh_base::{ChartLegendVariant, ScatterChartVariant, Size, StackVariant, chart_legend, scatter_chart, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrafficFlowMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrafficFlowMapProps {
    /// Each detector: east and north, in km.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// Each detector's speed, in km/h.
    #[prop(default)]
    pub speeds: Prop<Vec<f64>>,
    /// Each detector's vehicles per hour.
    #[prop(default)]
    pub volumes: Prop<Vec<f64>>,
    /// Dots or bubbles.
    #[prop(default)]
    pub variant: Prop<TrafficFlowMapVariant>,
}

/// The looks of [`TrafficFlowMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrafficFlowMapVariant {
    /// Dots.
    #[default]
    Scatter,
    /// Bubbles.
    Bubble,
}

/// What a [`TrafficFlowMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TrafficFlowMapEvent {
    /// The size measure was switched.
    #[args(measure)]
    Measure(u32),
}

/// the traffic flow map: the road detectors plotted by speed band, sized by speed or by volume, with the bands in a legend.
#[component]
pub fn TrafficFlowMap(props: TrafficFlowMapProps, cx: Scope<TrafficFlowMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let measure = signal(0u32);
            let band = |v: f64| if v >= 40.0 { 0.0 } else if v >= 20.0 { 1.0 } else { 2.0 };
            let marks = move || props.points.with(|p| (0..p.len()).map(|i| { let s = props.speeds.with(|v| v.get(i).copied().unwrap_or(0.0)); let size = if measure.get() == 0 { s } else { props.volumes.with(|v| v.get(i).copied().unwrap_or(0.0)) }; vec![band(s), p[i].first().copied().unwrap_or(0.0), p[i].get(1).copied().unwrap_or(0.0), size] }).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::TF_MEASURE()).items(split(copy::TF_MEASURES())).value(Prop::bind(move || measure.get())).size(Size::Small)
                        .on_change(move |i: &u32| { measure.set(*i); cx.emit(TrafficFlowMapEvent::Measure(*i)) })
                )
                .child(
                    scatter_chart().label(copy::TF_MAP()).series(split(copy::TF_BANDS())).points(Prop::bind(marks)).units(split(copy::TF_UNITS()))
                        .variant(Prop::bind(move || match props.variant.get() { TrafficFlowMapVariant::Scatter => ScatterChartVariant::Scatter, TrafficFlowMapVariant::Bubble => ScatterChartVariant::Bubble }))
                )
                .child(
                    chart_legend().label(copy::TF_LEGEND()).items(split(copy::TF_BANDS())).hidden(copy::TF_HIDDEN()).variant(ChartLegendVariant::Row)
                )
        })
    })
}
