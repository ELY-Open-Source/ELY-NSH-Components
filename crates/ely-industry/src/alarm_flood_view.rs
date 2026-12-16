//! 2266 AlarmFloodView: an alarm flood: alarms per ten minutes as bars against the flood threshold, a lamp while in flood, and the tags raising the most. (compose 247baaca)

use ely_nsh_base::{BarChartVariant, LedIndicatorVariant, ListVariant, Size, StackVariant, bar_chart, led_indicator, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AlarmFloodView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AlarmFloodViewProps {
    /// Each ten-minute slot.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// Alarms in each slot.
    #[prop(default)]
    pub rates: Prop<Vec<f64>>,
    /// Alarms per slot that make a flood.
    #[prop(default)]
    pub threshold: Prop<f64>,
    /// The tags raising the most.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// How many each raised.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// Histogram or grouped bars.
    #[prop(default)]
    pub variant: Prop<AlarmFloodViewVariant>,
}

/// The looks of [`AlarmFloodView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AlarmFloodViewVariant {
    /// A histogram.
    #[default]
    Histogram,
    /// Grouped bars.
    Grouped,
}

/// an alarm flood: alarms per ten minutes as bars against the flood threshold, a lamp while in flood, and the tags raising the most.
#[component]
pub fn AlarmFloodView(props: AlarmFloodViewProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    led_indicator().label(copy::AF_FLOOD()).lit(Prop::bind(move || props.rates.with(|r| r.last().copied().unwrap_or(0.0)) >= props.threshold.get())).on(copy::AF_ON()).off(copy::AF_OFF()).variant(LedIndicatorVariant::Accent)
                )
                .child(
                    bar_chart().label(copy::AF_TITLE()).series(split(copy::AF_SERIES())).categories(props.ticks).unit(copy::AF_UNIT())
                        .values(Prop::bind(move || vec![props.rates.get(), vec![props.threshold.get(); props.rates.with(|r| r.len())]]))
                        .variant(Prop::bind(move || match props.variant.get() { AlarmFloodViewVariant::Histogram => BarChartVariant::Histogram, AlarmFloodViewVariant::Grouped => BarChartVariant::Grouped }))
                )
                .child(
                    list().label(copy::AF_SOURCES()).items(props.sources).descriptions(props.counts).empty(copy::AF_EMPTY()).size(Size::Small).variant(ListVariant::Index)
                )
        })
    })
}
