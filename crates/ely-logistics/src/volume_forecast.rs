//! 0811 VolumeForecast: shipment volume for the days ahead as bars, lifted or lowered by a growth assumption on a knob, with the total and the busiest day as readings. (compose ad5a89da)

use ely_nsh_base::{BarChartVariant, KnobVariant, KpiStripVariant, StackVariant, bar_chart, knob, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VolumeForecast`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VolumeForecastProps {
    /// The days ahead.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// The base forecast for each.
    #[prop(default)]
    pub base: Prop<Vec<f64>>,
    /// Outline or inverse knob.
    #[prop(default)]
    pub variant: Prop<VolumeForecastVariant>,
}

/// The looks of [`VolumeForecast`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VolumeForecastVariant {
    /// An outline knob.
    #[default]
    Outline,
    /// An inverse knob.
    Inverse,
}

/// What a [`VolumeForecast`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VolumeForecastEvent {
    /// The growth assumption changed.
    #[args(percent)]
    Growth(f32),
}

/// shipment volume for the days ahead as bars, lifted or lowered by a growth assumption on a knob, with the total and the busiest day as readings.
#[component]
pub fn VolumeForecast(props: VolumeForecastProps, cx: Scope<VolumeForecastEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let growth = signal(0.0f32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let now = move || props.base.get().into_iter().map(|x| x * (1.0 + growth.get() as f64 / 100.0)).collect::<Vec<_>>();
            let busiest = move || { let v = now(); v.iter().enumerate().fold((0usize, f64::MIN), |a, (i, x)| if *x > a.1 { (i, *x) } else { a }).0 };
            stack().variant(StackVariant::Column)
                .child(
                    knob().label(copy::VF_GROWTH()).value(Prop::bind(move || growth.get())).min(-30.0).max(30.0).step(1.0)
                        .variant(Prop::bind(move || match props.variant.get() { VolumeForecastVariant::Outline => KnobVariant::Outline, VolumeForecastVariant::Inverse => KnobVariant::Inverse }))
                        .on_change(move |x: &f32| { growth.set(*x); cx.emit(VolumeForecastEvent::Growth(*x)) })
                )
                .child(
                    kpi_strip().label(copy::VF_READINGS()).items(split(copy::VF_NAMES())).variant(KpiStripVariant::Strip)
                        .values(Prop::bind(move || vec![SharedString::from(format!("{:.0}", now().iter().sum::<f64>())), props.days.with(|d| d.get(busiest()).cloned().unwrap_or_default())]))
                )
                .child(
                    bar_chart().label(copy::VF_CHART()).series(split(copy::VF_SERIES())).categories(props.days).values(Prop::bind(move || vec![now()])).unit(copy::VF_UNIT()).variant(BarChartVariant::Grouped)
                )
        })
    })
}
