//! 1690 ParkingAssist: parking sensors: lamps that fill as the front and rear close in, the nearest gap in centimetres, and what to do. (compose eaaaed5c)

use ely_nsh_base::{FrameVariant, LedBarVariant, MonoReadoutVariant, StackVariant, TextVariant, frame, led_bar, mono_readout, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ParkingAssist`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ParkingAssistProps {
    /// How close the front is, 0 clear to 1 touching.
    #[prop(default)]
    pub front: Prop<f32>,
    /// How close the rear is, 0 clear to 1 touching.
    #[prop(default)]
    pub rear: Prop<f32>,
    /// The nearest gap in cm.
    #[prop(default)]
    pub nearest: Prop<f64>,
    /// Block or dot lamps.
    #[prop(default)]
    pub variant: Prop<ParkingAssistVariant>,
}

/// The looks of [`ParkingAssist`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ParkingAssistVariant {
    /// Block lamps.
    #[default]
    Block,
    /// Dot lamps.
    Dot,
}

/// parking sensors: lamps that fill as the front and rear close in, the nearest gap in centimetres, and what to do.
#[component]
pub fn ParkingAssist(props: ParkingAssistProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let look = move || match props.variant.get() { ParkingAssistVariant::Block => LedBarVariant::Block, ParkingAssistVariant::Dot => LedBarVariant::Dot };
            frame().tag(copy::PA_TAG()).variant(FrameVariant::Bracket)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            led_bar().label(copy::PA_FRONT()).value(props.front).readout(copy::PA_PERCENT()).segments(8).variant(Prop::bind(look))
                        )
                        .child(
                            mono_readout().label(copy::PA_NEAREST()).value(Prop::bind(move || SharedString::from(format!("{:.0}", props.nearest.get())))).unit(copy::PA_UNIT()).places(3).variant(MonoReadoutVariant::Lcd)
                        )
                        .child(
                            led_bar().label(copy::PA_REAR()).value(props.rear).readout(copy::PA_PERCENT()).segments(8).variant(Prop::bind(look))
                        )
                        .child(
                            text().text(Prop::bind(move || SharedString::from(if props.front.get().max(props.rear.get()) > 0.8 { copy::PA_STOP() } else { copy::PA_GO() }))).variant(TextVariant::Muted)
                        )
                )
        })
    })
}
