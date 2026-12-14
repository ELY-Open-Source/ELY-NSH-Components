//! 1517 FridgePanel: the fridge: the fridge and freezer set points to scrub, a lamp when a door is left open, and a chip for fast freeze. (compose 7fde77d6)

use ely_nsh_base::{LedIndicatorVariant, NumberRange, Size, StackVariant, ToggleChipVariant, led_indicator, scrubbable_number, stack, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FridgePanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FridgePanelProps {
    /// The fridge set point in °C, 1 to 8.
    #[prop(default)]
    pub fridge: Prop<f64>,
    /// The freezer set point in °C, -24 to -14.
    #[prop(default)]
    pub freezer: Prop<f64>,
    /// A door is open.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Signal or accent lamp.
    #[prop(default)]
    pub variant: Prop<FridgePanelVariant>,
}

/// The looks of [`FridgePanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FridgePanelVariant {
    /// A signal lamp.
    #[default]
    Signal,
    /// An accent lamp.
    Accent,
}

/// What a [`FridgePanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FridgePanelEvent {
    /// The fridge set point moved.
    #[args(celsius)]
    Fridge(f64),
    /// The freezer set point moved.
    #[args(celsius)]
    Freezer(f64),
    /// Fast freeze was switched.
    #[args(on)]
    Fast(bool),
}

/// the fridge: the fridge and freezer set points to scrub, a lamp when a door is left open, and a chip for fast freeze.
#[component]
pub fn FridgePanel(props: FridgePanelProps, cx: Scope<FridgePanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            scrubbable_number().label(copy::FR_FRIDGE()).hint(copy::FR_HINT()).value(props.fridge).range(NumberRange::new(1.0, 8.0, 0.5)).format(copy::FR_DEGREES()).on_change(move |v: &f64| cx.emit(FridgePanelEvent::Fridge(*v)))
                        )
                        .child(
                            scrubbable_number().label(copy::FR_FREEZER()).hint(copy::FR_HINT()).value(props.freezer).range(NumberRange::new(-24.0, -14.0, 1.0)).format(copy::FR_DEGREES()).on_change(move |v: &f64| cx.emit(FridgePanelEvent::Freezer(*v)))
                        )
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(copy::FR_DOOR()).lit(props.open).on(copy::FR_DOOR_OPEN()).off(copy::FR_DOOR_SHUT())
                                .variant(Prop::bind(move || match props.variant.get() { FridgePanelVariant::Signal => LedIndicatorVariant::Signal, FridgePanelVariant::Accent => LedIndicatorVariant::Accent }))
                        )
                        .child(
                            toggle_chip().label(copy::FR_FAST()).variant(ToggleChipVariant::Ink).size(Size::Small).on_change(move |v: &bool| cx.emit(FridgePanelEvent::Fast(*v)))
                        )
                )
        })
    })
}
