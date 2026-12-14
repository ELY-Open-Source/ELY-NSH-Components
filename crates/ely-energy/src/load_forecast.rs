//! 2302 LoadForecast: the load forecast: the peak in a window, and the forecast against the actual load hour by hour. (compose df1b3680)

use ely_nsh_base::{LineChartVariant, MonoReadoutVariant, StackVariant, line_chart, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LoadForecast`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LoadForecastProps {
    /// The forecast peak.
    #[prop(default)]
    pub peak: Prop<SharedString>,
    /// The hours.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// The forecast load each hour.
    #[prop(default)]
    pub forecast: Prop<Vec<f64>>,
    /// The actual load so far.
    #[prop(default)]
    pub actual: Prop<Vec<f64>>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<LoadForecastVariant>,
}

/// The looks of [`LoadForecast`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LoadForecastVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// the load forecast: the peak in a window, and the forecast against the actual load hour by hour.
#[component]
pub fn LoadForecast(props: LoadForecastProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    mono_readout().label(copy::LF_PEAK()).value(props.peak).unit(copy::LF_MW()).places(6).variant(MonoReadoutVariant::Frame)
                )
                .child(
                    line_chart().label(copy::LF_TITLE()).series(split(copy::LF_SERIES())).values(Prop::bind(move || vec![props.forecast.get(), props.actual.get()])).ticks(props.hours).unit(copy::LF_MW())
                        .variant(Prop::bind(move || match props.variant.get() { LoadForecastVariant::Line => LineChartVariant::Line, LoadForecastVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
