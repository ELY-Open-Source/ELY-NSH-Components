//! 1619 FuelGauge: the fuel on a needle gauge from empty to full, a reserve lamp that lights low, and the range left. (compose eaaaed5c)

use ely_nsh_base::{AnalogGaugeVariant, LedIndicatorVariant, StackVariant, TextVariant, analog_gauge, led_indicator, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FuelGauge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FuelGaugeProps {
    /// The fuel left, 0 to 1.
    #[prop(default)]
    pub fuel: Prop<f32>,
    /// The range left.
    #[prop(default)]
    pub range: Prop<f64>,
    /// A panel or ink gauge.
    #[prop(default)]
    pub variant: Prop<FuelGaugeVariant>,
}

/// The looks of [`FuelGauge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FuelGaugeVariant {
    /// A panel gauge.
    #[default]
    Panel,
    /// An ink gauge.
    Ink,
}

/// the fuel on a needle gauge from empty to full, a reserve lamp that lights low, and the range left.
#[component]
pub fn FuelGauge(props: FuelGaugeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    analog_gauge().label(copy::FG_LABEL()).value(props.fuel).min(0.0).max(1.0).labels(split(copy::FG_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { FuelGaugeVariant::Panel => AnalogGaugeVariant::Panel, FuelGaugeVariant::Ink => AnalogGaugeVariant::Ink }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(copy::FG_RESERVE()).lit(Prop::bind(move || props.fuel.get() < 0.15)).on(copy::FG_LIT()).off(copy::FG_DARK()).variant(LedIndicatorVariant::Accent)
                        )
                        .child(
                            text().text(Prop::bind(move || SharedString::from(copy::FG_RANGE().replace("{km}", &format!("{:.0}", props.range.get()))))).variant(TextVariant::Muted)
                        )
                )
        })
    })
}
