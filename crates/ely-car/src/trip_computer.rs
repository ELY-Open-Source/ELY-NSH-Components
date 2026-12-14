//! 1625 TripComputer: the trip computer on a two-line LCD: distance and time, then average speed and use, a page at a time, and a key to reset the trip. (compose eaaaed5c)

use ely_nsh_base::{LcdReadoutVariant, Size, StackVariant, button, lcd_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TripComputer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TripComputerProps {
    /// The distance this trip.
    #[prop(default)]
    pub distance: Prop<f64>,
    /// The time this trip, in minutes.
    #[prop(default)]
    pub minutes: Prop<u32>,
    /// The average speed.
    #[prop(default)]
    pub speed: Prop<f64>,
    /// The average use per 100 km.
    #[prop(default)]
    pub usage: Prop<f64>,
    /// A backlit or reflective LCD.
    #[prop(default)]
    pub variant: Prop<TripComputerVariant>,
}

/// The looks of [`TripComputer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TripComputerVariant {
    /// A backlit LCD.
    #[default]
    Backlit,
    /// A reflective LCD.
    Reflective,
}

/// What a [`TripComputer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TripComputerEvent {
    /// Reset was pressed.
    Reset,
}

/// the trip computer on a two-line LCD: distance and time, then average speed and use, a page at a time, and a key to reset the trip.
#[component]
pub fn TripComputer(props: TripComputerProps, cx: Scope<TripComputerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let lines = move || vec![
              SharedString::from(copy::TR_DIST().replace("{km}", &format!("{:.1}", props.distance.get()))),
              SharedString::from(copy::TR_TIME().replace("{h}", &(props.minutes.get() / 60).to_string()).replace("{m}", &format!("{:02}", props.minutes.get() % 60))),
              SharedString::from(copy::TR_SPEED().replace("{v}", &format!("{:.0}", props.speed.get()))),
              SharedString::from(copy::TR_USE().replace("{u}", &format!("{:.1}", props.usage.get()))),
            ];
            stack().variant(StackVariant::Column)
                .child(
                    lcd_readout().label(copy::TR_LABEL()).lines(Prop::bind(lines)).labels(vec![SharedString::from(copy::TR_BACKLIGHT())])
                        .variant(Prop::bind(move || match props.variant.get() { TripComputerVariant::Backlit => LcdReadoutVariant::Backlit, TripComputerVariant::Reflective => LcdReadoutVariant::Reflective }))
                )
                .child(
                    button().label(copy::TR_RESET()).size(Size::Small).on_press(move || cx.emit(TripComputerEvent::Reset))
                )
        })
    })
}
