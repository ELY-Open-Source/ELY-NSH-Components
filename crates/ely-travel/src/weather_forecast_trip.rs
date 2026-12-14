//! 1832 WeatherForecastTrip: the weather where the trip goes: the temperature now on a segment readout with a line on it, and the days ahead as highs and lows. (compose f117ead0)

use ely_nsh_base::{LineChartVariant, SegmentDisplayVariant, StackVariant, TextVariant, line_chart, segment_display, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WeatherForecastTrip`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WeatherForecastTripProps {
    /// The temperature now.
    #[prop(default)]
    pub now: Prop<SharedString>,
    /// A line on the weather.
    #[prop(default)]
    pub summary: Prop<SharedString>,
    /// The days ahead.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Each day's high.
    #[prop(default)]
    pub highs: Prop<Vec<f64>>,
    /// Each day's low.
    #[prop(default)]
    pub lows: Prop<Vec<f64>>,
    /// A lit or LCD readout.
    #[prop(default)]
    pub variant: Prop<WeatherForecastTripVariant>,
}

/// The looks of [`WeatherForecastTrip`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WeatherForecastTripVariant {
    /// A lit readout.
    #[default]
    Led,
    /// An LCD readout.
    Lcd,
}

/// the weather where the trip goes: the temperature now on a segment readout with a line on it, and the days ahead as highs and lows.
#[component]
pub fn WeatherForecastTrip(props: WeatherForecastTripProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::WF_NOW()).value(props.now).unit(copy::WF_DEGREE()).places(3u32)
                                .variant(Prop::bind(move || match props.variant.get() { WeatherForecastTripVariant::Led => SegmentDisplayVariant::Led, WeatherForecastTripVariant::Lcd => SegmentDisplayVariant::Lcd }))
                        )
                        .child(
                            text().text(props.summary).variant(TextVariant::Body)
                        )
                )
                .child(
                    line_chart().label(copy::WF_AHEAD()).series(split(copy::WF_SERIES())).values(Prop::bind(move || vec![props.highs.get(), props.lows.get()])).ticks(props.days).unit(copy::WF_DEGREE()).variant(LineChartVariant::Line)
                )
        })
    })
}
