//! 0918 SpO2Gauge: blood oxygen saturation on a dial with the pulse beside it, and a warning once it falls below the alarm level. (compose 7c58d73b)

use ely_nsh_base::{CalloutVariant, GaugeChartVariant, MonoReadoutVariant, PanelVariant, Size, StackVariant, callout, gauge_chart, mono_readout, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SpO2Gauge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SpO2GaugeProps {
    /// Saturation, percent.
    #[prop(default)]
    pub value: Prop<f64>,
    /// Pulse, beats per minute.
    #[prop(default)]
    pub pulse: Prop<f64>,
    /// The alarm level, percent.
    #[prop(default)]
    pub alarm: Prop<f64>,
    /// An arc or a meter.
    #[prop(default)]
    pub variant: Prop<SpO2GaugeVariant>,
    /// The dial's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`SpO2Gauge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpO2GaugeVariant {
    /// An arc.
    #[default]
    Arc,
    /// A meter.
    Meter,
}

/// blood oxygen saturation on a dial with the pulse beside it, and a warning once it falls below the alarm level.
#[component]
pub fn SpO2Gauge(props: SpO2GaugeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let warn = dynamic(move || if props.value.get() < props.alarm.get() { callout().title(copy::OX_LOW()).body(copy::OX_LOW_BODY()).variant(CalloutVariant::Warning).into_element() } else { stack().into_element() });
            panel().title(copy::OX_TITLE()).variant(PanelVariant::Inset)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            gauge_chart().label(copy::OX_SPO2()).value(props.value).max(100.0).unit(copy::OX_PERCENT()).marks(split(copy::OX_MARKS())).size(props.size)
                                .variant(Prop::bind(move || match props.variant.get() { SpO2GaugeVariant::Arc => GaugeChartVariant::Arc, SpO2GaugeVariant::Meter => GaugeChartVariant::Meter }))
                        )
                        .child(
                            mono_readout().label(copy::OX_PULSE()).value(Prop::bind(move || SharedString::from(format!("{:.0}", props.pulse.get())))).unit(copy::OX_BPM()).places(3).variant(MonoReadoutVariant::Lcd)
                        )
                )
                .child(
                    warn
                )
        })
    })
}
