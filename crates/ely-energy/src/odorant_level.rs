//! 2408 OdorantLevel: the odorant tank: its level on a ring of lamps, a lamp once it runs low, and the injection rate to set. (compose df1b3680)

use ely_nsh_base::{LedIndicatorVariant, LedRingVariant, NumberFieldVariant, NumberRange, StackVariant, led_indicator, led_ring, number_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OdorantLevel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OdorantLevelProps {
    /// The tank level, 0 to 1.
    #[prop(default)]
    pub level: Prop<f32>,
    /// The injection rate, in mg/m³.
    #[prop(default)]
    pub rate: Prop<f64>,
    /// Signal or ink.
    #[prop(default)]
    pub variant: Prop<OdorantLevelVariant>,
}

/// The looks of [`OdorantLevel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OdorantLevelVariant {
    /// Signal.
    #[default]
    Signal,
    /// Ink.
    Ink,
}

/// What a [`OdorantLevel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OdorantLevelEvent {
    /// The injection rate changed.
    #[args(rate)]
    Rate(f64),
}

/// the odorant tank: its level on a ring of lamps, a lamp once it runs low, and the injection rate to set.
#[component]
pub fn OdorantLevel(props: OdorantLevelProps, cx: Scope<OdorantLevelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    led_ring().label(copy::OL_LEVEL()).modes(split(copy::OL_MODES())).value(props.level).mode(1).readout(copy::OL_READOUT())
                        .variant(Prop::bind(move || match props.variant.get() { OdorantLevelVariant::Signal => LedRingVariant::Signal, OdorantLevelVariant::Ink => LedRingVariant::Ink }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            led_indicator().label(copy::OL_LOW()).lit(Prop::bind(move || props.level.get() < 0.2)).on(copy::OL_REFILL()).off(copy::OL_OK()).variant(LedIndicatorVariant::Accent)
                        )
                        .child(
                            number_field().label(copy::OL_RATE()).value(props.rate).range(NumberRange::new(0.0, 40.0, 0.5)).units(vec![SharedString::from(copy::OL_UNIT())]).variant(NumberFieldVariant::Unit)
                                .on_change(move |v: &f64| cx.emit(OdorantLevelEvent::Rate(*v)))
                        )
                )
        })
    })
}
