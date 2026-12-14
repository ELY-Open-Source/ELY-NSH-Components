//! 1514 RobotVacuum: the robot vacuum: how much of the floor is done, a lamp while it runs, the suction, and keys to start, pause or send it home. (compose 7fde77d6)

use ely_nsh_base::{LedIndicatorVariant, ProgressRingVariant, Size, StackVariant, button_group, led_indicator, progress_ring, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RobotVacuum`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RobotVacuumProps {
    /// It is cleaning.
    #[prop(default)]
    pub running: Prop<bool>,
    /// The floor done, 0 to 100.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// Ticks or segments ring.
    #[prop(default)]
    pub variant: Prop<RobotVacuumVariant>,
}

/// The looks of [`RobotVacuum`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RobotVacuumVariant {
    /// A ticked ring.
    #[default]
    Ticks,
    /// A segmented ring.
    Segments,
}

/// What a [`RobotVacuum`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RobotVacuumEvent {
    /// A key was pressed: 0 start, 1 pause, 2 dock.
    #[args(action)]
    Act(u32),
    /// The suction changed: 0 quiet, 1 standard, 2 max.
    #[args(level)]
    Suction(u32),
}

/// the robot vacuum: how much of the floor is done, a lamp while it runs, the suction, and keys to start, pause or send it home.
#[component]
pub fn RobotVacuum(props: RobotVacuumProps, cx: Scope<RobotVacuumEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    progress_ring().label(copy::RV_DONE()).value(props.progress).format(copy::RV_PERCENT())
                        .variant(Prop::bind(move || match props.variant.get() { RobotVacuumVariant::Ticks => ProgressRingVariant::Ticks, RobotVacuumVariant::Segments => ProgressRingVariant::Segments }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            led_indicator().label(copy::RV_STATE()).lit(props.running).on(copy::RV_CLEANING()).off(copy::RV_IDLE()).variant(LedIndicatorVariant::Signal)
                        )
                        .child(
                            segmented_control().label(copy::RV_SUCTION()).items(split(copy::RV_LEVELS())).value(1).size(Size::Small).on_change(move |i: &u32| cx.emit(RobotVacuumEvent::Suction(*i)))
                        )
                        .child(
                            button_group().label(copy::RV_ACTIONS()).items(split(copy::RV_KEYS())).size(Size::Small).on_press(move |k: &u32| cx.emit(RobotVacuumEvent::Act(*k)))
                        )
                )
        })
    })
}
