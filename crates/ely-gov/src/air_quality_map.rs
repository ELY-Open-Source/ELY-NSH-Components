//! 2443 AirQualityMap: air quality across the city: the pollutant to show, the stations plotted by reading, and each station's reading in bars. (compose 5fb7f096)

use ely_nsh_base::{BarChartVariant, ScatterChartVariant, Size, StackVariant, bar_chart, scatter_chart, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AirQualityMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AirQualityMapProps {
    /// The stations.
    #[prop(default)]
    pub stations: Prop<Vec<SharedString>>,
    /// Each station: east, north, in km.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// Each station's reading of the pollutant shown.
    #[prop(default)]
    pub readings: Prop<Vec<f64>>,
    /// The pollutant shown.
    #[prop(default)]
    pub pollutant: Prop<u32>,
    /// Dots or bubbles.
    #[prop(default)]
    pub variant: Prop<AirQualityMapVariant>,
}

/// The looks of [`AirQualityMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AirQualityMapVariant {
    /// Dots.
    #[default]
    Scatter,
    /// Bubbles.
    Bubble,
}

/// What a [`AirQualityMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AirQualityMapEvent {
    /// Another pollutant was chosen.
    #[args(pollutant)]
    Pollutant(u32),
}

/// air quality across the city: the pollutant to show, the stations plotted by reading, and each station's reading in bars.
#[component]
pub fn AirQualityMap(props: AirQualityMapProps, cx: Scope<AirQualityMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let marks = move || props.points.with(|p| props.readings.with(|r| p.iter().enumerate().map(|(i, xy)| { let v = r.get(i).copied().unwrap_or(0.0); vec![if v > 100.0 { 1.0 } else { 0.0 }, xy.first().copied().unwrap_or(0.0), xy.get(1).copied().unwrap_or(0.0), v] }).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::AQ_POLLUTANT()).items(split(copy::AQ_POLLUTANTS())).value(props.pollutant).size(Size::Small).on_change(move |i: &u32| cx.emit(AirQualityMapEvent::Pollutant(*i)))
                )
                .child(
                    scatter_chart().label(copy::AQ_MAP()).series(split(copy::AQ_BANDS())).points(Prop::bind(marks)).units(split(copy::AQ_UNITS()))
                        .variant(Prop::bind(move || match props.variant.get() { AirQualityMapVariant::Scatter => ScatterChartVariant::Scatter, AirQualityMapVariant::Bubble => ScatterChartVariant::Bubble }))
                )
                .child(
                    bar_chart().label(copy::AQ_STATIONS()).series(split(copy::AQ_SERIES())).values(Prop::bind(move || vec![props.readings.get()])).categories(props.stations).unit(copy::AQ_UNIT()).variant(BarChartVariant::Grouped)
                )
        })
    })
}
