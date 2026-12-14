//! 2485 TrafficForecast: a traffic forecast: how far ahead to look, the counted and forecast volume by hour, and advice on the coming peak. (compose 13cd6e1b)

use ely_nsh_base::{CalloutVariant, LineChartVariant, Size, StackVariant, callout, line_chart, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrafficForecast`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrafficForecastProps {
    /// The hours.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// Vehicles counted so far.
    #[prop(default)]
    pub counted: Prop<Vec<f64>>,
    /// Vehicles forecast.
    #[prop(default)]
    pub forecast: Prop<Vec<f64>>,
    /// When the peak comes.
    #[prop(default)]
    pub peak: Prop<SharedString>,
    /// How far ahead: 0 one hour, 1 three hours, 2 a day.
    #[prop(default)]
    pub horizon: Prop<u32>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<TrafficForecastVariant>,
}

/// The looks of [`TrafficForecast`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrafficForecastVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// What a [`TrafficForecast`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TrafficForecastEvent {
    /// How far ahead changed.
    #[args(horizon)]
    Horizon(u32),
}

/// a traffic forecast: how far ahead to look, the counted and forecast volume by hour, and advice on the coming peak.
#[component]
pub fn TrafficForecast(props: TrafficForecastProps, cx: Scope<TrafficForecastEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::TC_AHEAD()).items(split(copy::TC_HORIZONS())).value(props.horizon).size(Size::Small).on_change(move |i: &u32| cx.emit(TrafficForecastEvent::Horizon(*i)))
                )
                .child(
                    line_chart().label(copy::TC_CHART()).series(split(copy::TC_SERIES())).values(Prop::bind(move || vec![props.counted.get(), props.forecast.get()])).ticks(props.hours).unit(copy::TC_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { TrafficForecastVariant::Line => LineChartVariant::Line, TrafficForecastVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    callout().title(Prop::bind(move || SharedString::from(copy::TC_PEAK().replace("{time}", &props.peak.get())))).body(copy::TC_ADVICE()).variant(CalloutVariant::Note)
                )
        })
    })
}
