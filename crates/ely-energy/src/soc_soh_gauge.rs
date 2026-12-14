//! 2340 SocSohGauge: charge and health: the state of charge on a dial and the state of health on a bar of lamps. (compose df1b3680)

use ely_nsh_base::{GaugeChartVariant, LedBarVariant, StackVariant, gauge_chart, led_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SocSohGauge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SocSohGaugeProps {
    /// The state of charge, in percent.
    #[prop(default)]
    pub soc: Prop<f64>,
    /// The state of health, 0 to 1.
    #[prop(default)]
    pub soh: Prop<f32>,
    /// An arc or a meter.
    #[prop(default)]
    pub variant: Prop<SocSohGaugeVariant>,
}

/// The looks of [`SocSohGauge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SocSohGaugeVariant {
    /// An arc.
    #[default]
    Arc,
    /// A meter.
    Meter,
}

/// charge and health: the state of charge on a dial and the state of health on a bar of lamps.
#[component]
pub fn SocSohGauge(props: SocSohGaugeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    gauge_chart().label(copy::SG_SOC()).value(props.soc).max(100.0).unit(copy::SG_PERCENT()).marks(split(copy::SG_MARKS()))
                        .variant(Prop::bind(move || match props.variant.get() { SocSohGaugeVariant::Arc => GaugeChartVariant::Arc, SocSohGaugeVariant::Meter => GaugeChartVariant::Meter }))
                )
                .child(
                    led_bar().label(copy::SG_SOH()).value(props.soh).readout(copy::SG_READOUT()).segments(10).variant(LedBarVariant::Block)
                )
        })
    })
}
