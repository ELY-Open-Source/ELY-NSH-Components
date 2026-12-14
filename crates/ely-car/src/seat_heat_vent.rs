//! 1673 SeatHeatVent: seat heating and cooling for the front seats, a lever each that clicks through off and three levels. (compose eaaaed5c)

use ely_nsh_base::{ToggleLeverEvent, ToggleLeverVariant, toggle_lever};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SeatHeatVent`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SeatHeatVentProps {
    /// Driver heat, driver vent, passenger heat, passenger vent, each 0 off to 3.
    #[prop(default)]
    pub values: Prop<Vec<u32>>,
    /// Bat or rocker levers.
    #[prop(default)]
    pub variant: Prop<SeatHeatVentVariant>,
}

/// The looks of [`SeatHeatVent`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SeatHeatVentVariant {
    /// Bat levers.
    #[default]
    Bat,
    /// Rocker levers.
    Rocker,
}

/// What a [`SeatHeatVent`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SeatHeatVentEvent {
    /// A lever was thrown.
    #[args(lever, level)]
    Change(u32, u32),
}

/// seat heating and cooling for the front seats, a lever each that clicks through off and three levels.
#[component]
pub fn SeatHeatVent(props: SeatHeatVentProps, cx: Scope<SeatHeatVentEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            toggle_lever().labels(split(copy::SH_LEVERS())).positions(vec![split(copy::SH_LEVELS()); 4]).values(props.values)
                .variant(Prop::bind(move || match props.variant.get() { SeatHeatVentVariant::Bat => ToggleLeverVariant::Bat, SeatHeatVentVariant::Rocker => ToggleLeverVariant::Rocker }))
                .on_change(move |e: &ToggleLeverEvent| { let ToggleLeverEvent::Change(l, v) = e; cx.emit(SeatHeatVentEvent::Change(*l, *v)) })
        })
    })
}
