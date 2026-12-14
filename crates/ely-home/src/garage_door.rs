//! 1511 GarageDoor: the garage door: how far it is up as a row of lamps, a lamp while it stands open, and a key held down to move it. (compose 7fde77d6)

use ely_nsh_base::{HoldButtonVariant, LedBarVariant, LedIndicatorVariant, StackVariant, hold_button, led_bar, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GarageDoor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GarageDoorProps {
    /// The door is up.
    #[prop(default)]
    pub open: Prop<bool>,
    /// How far it is up, 0 to 1.
    #[prop(default)]
    pub height: Prop<f32>,
    /// Block or dot lamps.
    #[prop(default)]
    pub variant: Prop<GarageDoorVariant>,
}

/// The looks of [`GarageDoor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GarageDoorVariant {
    /// Block lamps.
    #[default]
    Block,
    /// Dot lamps.
    Dot,
}

/// What a [`GarageDoor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GarageDoorEvent {
    /// The door was sent up or down.
    #[args(open)]
    Move(bool),
}

/// the garage door: how far it is up as a row of lamps, a lamp while it stands open, and a key held down to move it.
#[component]
pub fn GarageDoor(props: GarageDoorProps, cx: Scope<GarageDoorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    led_indicator().label(copy::GD_STATE()).lit(props.open).on(copy::GD_OPEN()).off(copy::GD_CLOSED()).variant(LedIndicatorVariant::Accent)
                )
                .child(
                    led_bar().label(copy::GD_HEIGHT()).value(props.height).readout(copy::GD_PERCENT()).segments(8)
                        .variant(Prop::bind(move || match props.variant.get() { GarageDoorVariant::Block => LedBarVariant::Block, GarageDoorVariant::Dot => LedBarVariant::Dot }))
                )
                .child(
                    hold_button().label(Prop::bind(move || SharedString::from(if props.open.get() { copy::GD_CLOSE() } else { copy::GD_RAISE() }))).variant(HoldButtonVariant::Confirm)
                        .on_confirm(move || cx.emit(GarageDoorEvent::Move(!props.open.get())))
                )
        })
    })
}
