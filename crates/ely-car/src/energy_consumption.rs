//! 1633 EnergyConsumption: the energy used per 100 km over the last stretch: its average, best and worst in a strip over the trace. (compose eaaaed5c)

use ely_nsh_base::{KpiStripVariant, LineChartVariant, PanelVariant, StackVariant, kpi_strip, line_chart, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EnergyConsumption`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EnergyConsumptionProps {
    /// The use per 100 km over the stretch, oldest first.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// The distance under each value.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// A line or area trace.
    #[prop(default)]
    pub variant: Prop<EnergyConsumptionVariant>,
}

/// The looks of [`EnergyConsumption`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EnergyConsumptionVariant {
    /// A line.
    #[default]
    Line,
    /// An area.
    Area,
}

/// the energy used per 100 km over the last stretch: its average, best and worst in a strip over the trace.
#[component]
pub fn EnergyConsumption(props: EnergyConsumptionProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let figures = move || props.values.with(|v| {
              let avg = v.iter().sum::<f64>() / v.len().max(1) as f64;
              let low = v.iter().cloned().fold(f64::INFINITY, f64::min);
              let high = v.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
              [avg, low, high].iter().map(|x| SharedString::from(copy::EC_VALUE().replace("{u}", &format!("{:.1}", if x.is_finite() { *x } else { 0.0 })))).collect::<Vec<_>>()
            });
            panel().title(copy::EC_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            kpi_strip().label(copy::EC_LABEL()).items(split(copy::EC_ITEMS())).values(Prop::bind(figures)).variant(KpiStripVariant::Strip)
                        )
                        .child(
                            line_chart().label(copy::EC_LABEL()).series(vec![SharedString::from(copy::EC_SERIES())]).values(Prop::bind(move || vec![props.values.get()])).ticks(props.ticks).unit(copy::EC_UNIT())
                                .variant(Prop::bind(move || match props.variant.get() { EnergyConsumptionVariant::Line => LineChartVariant::Line, EnergyConsumptionVariant::Area => LineChartVariant::Area }))
                        )
                )
        })
    })
}
