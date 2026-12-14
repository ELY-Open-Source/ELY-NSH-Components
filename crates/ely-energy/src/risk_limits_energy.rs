//! 2372 RiskLimitsEnergy: energy risk limits: each limit's use on a dial, and a lamp once any limit is breached. (compose df1b3680)

use ely_nsh_base::{GaugeChartVariant, LedIndicatorVariant, Size, StackVariant, gauge_chart, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RiskLimitsEnergy`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RiskLimitsEnergyProps {
    /// Each limit.
    #[prop(default)]
    pub limits: Prop<Vec<SharedString>>,
    /// Each limit's use, in percent.
    #[prop(default)]
    pub used: Prop<Vec<f64>>,
    /// Arcs or meters.
    #[prop(default)]
    pub variant: Prop<RiskLimitsEnergyVariant>,
}

/// The looks of [`RiskLimitsEnergy`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RiskLimitsEnergyVariant {
    /// Arcs.
    #[default]
    Arc,
    /// Meters.
    Meter,
}

/// energy risk limits: each limit's use on a dial, and a lamp once any limit is breached.
#[component]
pub fn RiskLimitsEnergy(props: RiskLimitsEnergyProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let dials = dynamic(move || stack().variant(StackVariant::Grid).columns(2).children(props.limits.get().into_iter().enumerate().map(move |(i, l)|
              gauge_chart().label(l).value(props.used.with(|u| u.get(i).copied().unwrap_or(0.0))).max(100.0).unit(copy::RL_PERCENT()).marks(split(copy::RL_MARKS())).size(Size::Small)
                .variant(match props.variant.get() { RiskLimitsEnergyVariant::Arc => GaugeChartVariant::Arc, RiskLimitsEnergyVariant::Meter => GaugeChartVariant::Meter }).into_element()).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    led_indicator().label(copy::RL_BREACH()).lit(Prop::bind(move || props.used.with(|u| u.iter().any(|v| *v > 100.0)))).on(copy::RL_YES()).off(copy::RL_NO()).variant(LedIndicatorVariant::Accent)
                )
                .child(
                    dials
                )
        })
    })
}
