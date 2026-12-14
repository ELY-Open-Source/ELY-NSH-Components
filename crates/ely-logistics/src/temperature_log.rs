//! 0771 TemperatureLog: a reefer's temperature over the trip as a trace between its low and high limits, a lamp lit while it is out of range, and each excursion listed. (compose ad5a89da)

use ely_nsh_base::{LedIndicatorVariant, LineChartVariant, ListVariant, Size, StackVariant, led_indicator, line_chart, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TemperatureLog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TemperatureLogProps {
    /// The reading times.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The temperature at each, in °C.
    #[prop(default)]
    pub readings: Prop<Vec<f64>>,
    /// The low and high limits.
    #[prop(default)]
    pub limits: Prop<Vec<f64>>,
    /// Each excursion: when and how long.
    #[prop(default)]
    pub excursions: Prop<Vec<SharedString>>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<TemperatureLogVariant>,
}

/// The looks of [`TemperatureLog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TemperatureLogVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// a reefer's temperature over the trip as a trace between its low and high limits, a lamp lit while it is out of range, and each excursion listed.
#[component]
pub fn TemperatureLog(props: TemperatureLogProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let limit = move |i: usize| props.limits.with(|l| l.get(i).copied().unwrap_or_default());
            let flat = move |x: f64| vec![x; props.readings.with(|r| r.len())];
            let out = move || props.readings.with(|r| r.last().map(|t| *t < limit(0) || *t > limit(1)).unwrap_or(false));
            stack().variant(StackVariant::Column)
                .child(
                    led_indicator().label(copy::TG_RANGE()).lit(Prop::bind(out)).on(copy::TG_OUT()).off(copy::TG_IN()).variant(LedIndicatorVariant::Signal)
                )
                .child(
                    line_chart().label(copy::TG_CHART()).series(split(copy::TG_SERIES())).ticks(props.ticks).unit(copy::TG_UNIT())
                        .values(Prop::bind(move || vec![props.readings.get(), flat(limit(0)), flat(limit(1))]))
                        .variant(Prop::bind(move || match props.variant.get() { TemperatureLogVariant::Line => LineChartVariant::Line, TemperatureLogVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    list().label(copy::TG_EXCURSIONS()).items(props.excursions).empty(copy::TG_NONE()).variant(ListVariant::Index).size(Size::Small)
                )
        })
    })
}
