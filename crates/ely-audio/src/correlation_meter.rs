//! 1302 CorrelationMeter: how the left and right channels agree: the scope of the stereo image, a needle from out of phase to mono, and a warning while out of phase. (compose 39f40aa2)

use ely_nsh_base::{AnalogGaugeVariant, CalloutVariant, GoniometerVariant, Size, StackVariant, TextVariant, analog_gauge, callout, goniometer, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CorrelationMeter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CorrelationMeterProps {
    /// The correlation, -1 out of phase to 1 mono.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The level, 0 to 1.
    #[prop(default)]
    pub level: Prop<f32>,
    /// Inverse or outline scope.
    #[prop(default)]
    pub variant: Prop<CorrelationMeterVariant>,
}

/// The looks of [`CorrelationMeter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CorrelationMeterVariant {
    /// An inverse scope.
    #[default]
    Inverse,
    /// An outlined scope.
    Outline,
}

/// how the left and right channels agree: the scope of the stereo image, a needle from out of phase to mono, and a warning while out of phase.
#[component]
pub fn CorrelationMeter(props: CorrelationMeterProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let warn = dynamic(move || if props.value.get() < 0.0 { callout().title(copy::CO_WARN()).body(copy::CO_WARN_BODY()).variant(CalloutVariant::Warning).into_element() } else { text().variant(TextVariant::Muted).text(SharedString::from(copy::CO_OK())).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            goniometer().label(copy::CO_SCOPE()).value(props.value).level(props.level).labels(split(copy::CO_WORDS())).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { CorrelationMeterVariant::Inverse => GoniometerVariant::Inverse, CorrelationMeterVariant::Outline => GoniometerVariant::Outline }))
                        )
                        .child(
                            analog_gauge().label(copy::CO_NEEDLE()).value(props.value).min(-1.0).max(1.0).labels(split(copy::CO_SCALE())).variant(AnalogGaugeVariant::Panel).size(Size::Small)
                        )
                )
                .child(
                    warn
                )
        })
    })
}
