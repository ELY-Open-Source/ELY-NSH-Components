//! 1446 ExposureControls: exposure: compensation in thirds of a stop, the metering mode, and a chip to lock the exposure. (compose dd463052)

use ely_nsh_base::{NumberRange, Size, SliderVariant, StackVariant, ToggleChipVariant, segmented_control, slider, stack, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ExposureControls`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ExposureControlsProps {
    /// The compensation in stops, -3 to 3.
    #[prop(default)]
    pub ev: Prop<f64>,
    /// The metering: 0 matrix, 1 center, 2 spot.
    #[prop(default)]
    pub metering: Prop<u32>,
    /// Steps or bar rail.
    #[prop(default)]
    pub variant: Prop<ExposureControlsVariant>,
}

/// The looks of [`ExposureControls`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ExposureControlsVariant {
    /// A stepped rail.
    #[default]
    Steps,
    /// A bar rail.
    Bar,
}

/// What a [`ExposureControls`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ExposureControlsEvent {
    /// The compensation moved.
    #[args(stops)]
    Ev(f64),
    /// The metering changed.
    #[args(mode)]
    Metering(u32),
    /// The exposure was locked or freed.
    #[args(on)]
    Lock(bool),
}

/// exposure: compensation in thirds of a stop, the metering mode, and a chip to lock the exposure.
#[component]
pub fn ExposureControls(props: ExposureControlsProps, cx: Scope<ExposureControlsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    slider().label(copy::EX_EV()).format(copy::EX_STOPS()).value(Prop::bind(move || vec![props.ev.get()])).range(NumberRange::new(-3.0, 3.0, 0.3)).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ExposureControlsVariant::Steps => SliderVariant::Steps, ExposureControlsVariant::Bar => SliderVariant::Bar }))
                        .on_change(move |v: &Vec<f64>| cx.emit(ExposureControlsEvent::Ev(v.first().copied().unwrap_or(0.0))))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::EX_METERING()).items(split(copy::EX_MODES())).value(props.metering).size(Size::Small).on_change(move |i: &u32| cx.emit(ExposureControlsEvent::Metering(*i)))
                        )
                        .child(
                            toggle_chip().label(copy::EX_LOCK()).variant(ToggleChipVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(ExposureControlsEvent::Lock(*v)))
                        )
                )
        })
    })
}
