//! 0778 ColdChainMonitor: every cold compartment's temperature on a gauge of its own, door and power state as lamps, the last hours as a trace, and an alert while any is out of range. (compose ad5a89da)

use ely_nsh_base::{AlertVariant, GaugeChartVariant, Size, SparklineVariant, StackVariant, alert, gauge_chart, led_indicator, mono_readout, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ColdChainMonitor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ColdChainMonitorProps {
    /// The compartments.
    #[prop(default)]
    pub compartments: Prop<Vec<SharedString>>,
    /// Each one's temperature in °C.
    #[prop(default)]
    pub temperatures: Prop<Vec<f64>>,
    /// The low and high limits.
    #[prop(default)]
    pub limits: Prop<Vec<f64>>,
    /// The compartments with a door open.
    #[prop(default)]
    pub doors: Prop<Vec<u32>>,
    /// The warmest compartment over recent hours.
    #[prop(default)]
    pub trend: Prop<Vec<f64>>,
    /// Arc or meter gauges.
    #[prop(default)]
    pub variant: Prop<ColdChainMonitorVariant>,
}

/// The looks of [`ColdChainMonitor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ColdChainMonitorVariant {
    /// Arc gauges.
    #[default]
    Arc,
    /// Meter gauges.
    Meter,
}

/// every cold compartment's temperature on a gauge of its own, door and power state as lamps, the last hours as a trace, and an alert while any is out of range.
#[component]
pub fn ColdChainMonitor(props: ColdChainMonitorProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let limit = move |i: usize| props.limits.with(|l| l.get(i).copied().unwrap_or_default());
            let out = move || props.temperatures.with(|t| t.iter().any(|x| *x < limit(0) || *x > limit(1)));
            let gauges = dynamic(move || stack().variant(StackVariant::Fold).children(props.compartments.get().into_iter().enumerate().map(|(i, name)|
                stack().variant(StackVariant::Column)
                    .child(gauge_chart().label(name).value(props.temperatures.with(|t| t.get(i).copied().unwrap_or_default()) + 30.0).max(60.0).unit(copy::CM_OFFSET()).marks(split(copy::CM_MARKS())).size(Size::Small)
                        .variant(match props.variant.get() { ColdChainMonitorVariant::Arc => GaugeChartVariant::Arc, ColdChainMonitorVariant::Meter => GaugeChartVariant::Meter }))
                    .child(mono_readout().label(copy::CM_NOW()).value(SharedString::from(format!("{:.1}", props.temperatures.with(|t| t.get(i).copied().unwrap_or_default())))).unit(copy::CM_UNIT()).size(Size::Small))
                    .child(led_indicator().label(copy::CM_DOOR()).lit(props.doors.with(|d| d.contains(&(i as u32)))).on(copy::CM_OPEN()).off(copy::CM_SHUT()).size(Size::Small))
            )).into_element());
            let alarm = dynamic(move || if out() { alert().title(copy::CM_ALARM()).body(copy::CM_ALARM_BODY()).variant(AlertVariant::Danger).into_element() } else { stack().into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    alarm
                )
                .child(
                    gauges
                )
                .child(
                    sparkline().label(copy::CM_TREND()).values(props.trend).unit(copy::CM_UNIT()).variant(SparklineVariant::Line)
                )
        })
    })
}
