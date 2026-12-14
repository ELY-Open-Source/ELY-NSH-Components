//! 0740 ZoneUtilization: how full each zone is as stacked bars of used and free space, with the whole site's use on a gauge. (compose ad5a89da)

use ely_nsh_base::{BarChartVariant, GaugeChartVariant, StackVariant, bar_chart, gauge_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ZoneUtilization`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ZoneUtilizationProps {
    /// The zones.
    #[prop(default)]
    pub zones: Prop<Vec<SharedString>>,
    /// Each zone's used pallet places.
    #[prop(default)]
    pub used: Prop<Vec<f64>>,
    /// Each zone's pallet places.
    #[prop(default)]
    pub capacity: Prop<Vec<f64>>,
    /// An arc or meter gauge.
    #[prop(default)]
    pub variant: Prop<ZoneUtilizationVariant>,
}

/// The looks of [`ZoneUtilization`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ZoneUtilizationVariant {
    /// An arc gauge.
    #[default]
    Arc,
    /// A meter gauge.
    Meter,
}

/// how full each zone is as stacked bars of used and free space, with the whole site's use on a gauge.
#[component]
pub fn ZoneUtilization(props: ZoneUtilizationProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let free = move || props.capacity.with(|c| props.used.with(|u| c.iter().enumerate().map(|(i, cap)| (cap - u.get(i).copied().unwrap_or_default()).max(0.0)).collect::<Vec<_>>()));
            let share = move || { let cap: f64 = props.capacity.with(|c| c.iter().sum()); if cap > 0.0 { props.used.with(|u| u.iter().sum::<f64>()) / cap * 100.0 } else { 0.0 } };
            stack().variant(StackVariant::Fold)
                .child(
                    bar_chart().label(copy::ZU_CHART()).series(split(copy::ZU_SERIES())).values(Prop::bind(move || vec![props.used.get(), free()])).categories(props.zones).unit(copy::ZU_UNIT()).variant(BarChartVariant::Stacked)
                )
                .child(
                    gauge_chart().label(copy::ZU_SITE()).value(Prop::bind(share)).max(100.0).unit(copy::ZU_PERCENT()).marks(split(copy::ZU_MARKS()))
                        .variant(Prop::bind(move || match props.variant.get() { ZoneUtilizationVariant::Arc => GaugeChartVariant::Arc, ZoneUtilizationVariant::Meter => GaugeChartVariant::Meter }))
                )
        })
    })
}
