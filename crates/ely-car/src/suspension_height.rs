//! 1684 SuspensionHeight: the ride height: a stepped slider from low to high, the ground clearance in millimetres, and a switch to lower it at speed. (compose eaaaed5c)

use ely_nsh_base::{MonoReadoutVariant, NumberRange, SliderVariant, StackVariant, mono_readout, slider, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SuspensionHeight`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SuspensionHeightProps {
    /// The step: 0 low to 4 high.
    #[prop(default)]
    pub height: Prop<f64>,
    /// The ground clearance in mm.
    #[prop(default)]
    pub clearance: Prop<f64>,
    /// It lowers itself at speed.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// An LCD or framed readout.
    #[prop(default)]
    pub variant: Prop<SuspensionHeightVariant>,
}

/// The looks of [`SuspensionHeight`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SuspensionHeightVariant {
    /// An LCD readout.
    #[default]
    Lcd,
    /// A framed readout.
    Frame,
}

/// What a [`SuspensionHeight`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SuspensionHeightEvent {
    /// The height moved.
    #[args(step)]
    Height(f64),
    /// The switch changed.
    #[args(on)]
    Auto(bool),
}

/// the ride height: a stepped slider from low to high, the ground clearance in millimetres, and a switch to lower it at speed.
#[component]
pub fn SuspensionHeight(props: SuspensionHeightProps, cx: Scope<SuspensionHeightEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            slider().label(copy::SU_HEIGHT()).format(copy::SU_STEP()).value(Prop::bind(move || vec![props.height.get()])).range(NumberRange::new(0.0, 4.0, 1.0)).variant(SliderVariant::Vertical)
                                .on_change(move |v: &Vec<f64>| cx.emit(SuspensionHeightEvent::Height(v.first().copied().unwrap_or(0.0))))
                        )
                        .child(
                            mono_readout().label(copy::SU_CLEARANCE()).value(Prop::bind(move || SharedString::from(format!("{:.0}", props.clearance.get())))).unit(copy::SU_UNIT()).places(3)
                                .variant(Prop::bind(move || match props.variant.get() { SuspensionHeightVariant::Lcd => MonoReadoutVariant::Lcd, SuspensionHeightVariant::Frame => MonoReadoutVariant::Frame }))
                        )
                )
                .child(
                    switch().label(copy::SU_AUTO()).hint(copy::SU_HINT()).on(copy::SU_ON()).off(copy::SU_OFF()).checked(props.checked).on_change(move |v: &bool| cx.emit(SuspensionHeightEvent::Auto(*v)))
                )
        })
    })
}
