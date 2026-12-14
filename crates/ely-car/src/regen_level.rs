//! 1685 RegenLevel: how hard the car brakes itself on lifting off: the level on a click knob, one-pedal driving, and the power coming back now. (compose eaaaed5c)

use ely_nsh_base::{LedBarVariant, StackVariant, checkbox, led_bar, stack, stepped_knob};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RegenLevel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RegenLevelProps {
    /// The level: 0 low, 1 standard, 2 high.
    #[prop(default)]
    pub level: Prop<u32>,
    /// One-pedal driving is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The power coming back now, 0 to 1 of the most.
    #[prop(default)]
    pub power: Prop<f32>,
    /// Block or dot lamps.
    #[prop(default)]
    pub variant: Prop<RegenLevelVariant>,
}

/// The looks of [`RegenLevel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RegenLevelVariant {
    /// Block lamps.
    #[default]
    Block,
    /// Dot lamps.
    Dot,
}

/// What a [`RegenLevel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RegenLevelEvent {
    /// The knob was turned.
    #[args(level)]
    Level(u32),
    /// One-pedal driving was switched.
    #[args(on)]
    OnePedal(bool),
}

/// how hard the car brakes itself on lifting off: the level on a click knob, one-pedal driving, and the power coming back now.
#[component]
pub fn RegenLevel(props: RegenLevelProps, cx: Scope<RegenLevelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            stepped_knob().label(copy::RL_LEVEL()).positions(split(copy::RL_LEVELS())).value(props.level).on_change(move |i: &u32| cx.emit(RegenLevelEvent::Level(*i)))
                        )
                        .child(
                            led_bar().label(copy::RL_NOW()).value(props.power).readout(copy::RL_PERCENT()).segments(12)
                                .variant(Prop::bind(move || match props.variant.get() { RegenLevelVariant::Block => LedBarVariant::Block, RegenLevelVariant::Dot => LedBarVariant::Dot }))
                        )
                )
                .child(
                    checkbox().label(copy::RL_ONE_PEDAL()).hint(copy::RL_HINT()).checked(props.checked).on_change(move |v: &bool| cx.emit(RegenLevelEvent::OnePedal(*v)))
                )
        })
    })
}
