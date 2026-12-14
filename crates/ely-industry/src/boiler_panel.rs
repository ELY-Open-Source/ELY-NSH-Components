//! 2283 BoilerPanel: a boiler's panel: drum level as a lit bar, steam pressure in figures, a lamp for the flame, and a knob for the firing rate. (compose 0b56c0d9)

use ely_nsh_base::{KnobVariant, LedBarVariant, LedIndicatorVariant, NumberDisplayVariant, StackVariant, knob, led_bar, led_indicator, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BoilerPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BoilerPanelProps {
    /// Drum level, 0 to 1.
    #[prop(default)]
    pub level: Prop<f32>,
    /// Steam pressure in bar.
    #[prop(default)]
    pub pressure: Prop<f64>,
    /// Firing rate, 0 to 100 percent.
    #[prop(default)]
    pub firing: Prop<f32>,
    /// Whether the flame is proven.
    #[prop(default)]
    pub lit: Prop<bool>,
    /// Block or dot level.
    #[prop(default)]
    pub variant: Prop<BoilerPanelVariant>,
}

/// The looks of [`BoilerPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BoilerPanelVariant {
    /// A block level.
    #[default]
    Block,
    /// A dot level.
    Dot,
}

/// What a [`BoilerPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BoilerPanelEvent {
    /// The firing rate was set.
    #[args(rate)]
    Firing(f32),
}

/// a boiler's panel: drum level as a lit bar, steam pressure in figures, a lamp for the flame, and a knob for the firing rate.
#[component]
pub fn BoilerPanel(props: BoilerPanelProps, cx: Scope<BoilerPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(copy::BO_FLAME()).lit(props.lit).on(copy::BO_PROVEN()).off(copy::BO_OUT()).variant(LedIndicatorVariant::Signal)
                        )
                        .child(
                            number_display().label(copy::BO_PRESSURE()).value(props.pressure).decimals(1u32).unit(copy::BO_BAR()).variant(NumberDisplayVariant::Plain)
                        )
                )
                .child(
                    led_bar().label(copy::BO_LEVEL()).value(props.level).readout(copy::BO_READOUT()).segments(12u32)
                        .variant(Prop::bind(move || match props.variant.get() { BoilerPanelVariant::Block => LedBarVariant::Block, BoilerPanelVariant::Dot => LedBarVariant::Dot }))
                )
                .child(
                    knob().label(copy::BO_FIRING()).value(props.firing).min(0.0).max(100.0).step(5.0).variant(KnobVariant::Outline).on_change(move |v: &f32| cx.emit(BoilerPanelEvent::Firing(*v)))
                )
        })
    })
}
