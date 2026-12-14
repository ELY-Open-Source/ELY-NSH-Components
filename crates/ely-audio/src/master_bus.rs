//! 1298 MasterBus: the main output: left and right VU meters, the main fader, the limiter on or off, and the true peak so far. (compose 39f40aa2)

use ely_nsh_base::{FaderVariant, Size, StackVariant, VuMeterVariant, fader, mono_readout, power_toggle, stack, vu_meter};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MasterBus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MasterBusProps {
    /// The left and right levels in VU, -20 to 3.
    #[prop(default)]
    pub levels: Prop<Vec<f32>>,
    /// The main fader in dB, -60 to 6.
    #[prop(default)]
    pub fader: Prop<f32>,
    /// The true peak so far in dBTP.
    #[prop(default)]
    pub peak: Prop<f32>,
    /// The limiter is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Window or ink meters.
    #[prop(default)]
    pub variant: Prop<MasterBusVariant>,
}

/// The looks of [`MasterBus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MasterBusVariant {
    /// Meter windows.
    #[default]
    Window,
    /// Ink meters.
    Ink,
}

/// What a [`MasterBus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MasterBusEvent {
    /// The fader moved.
    #[args(db)]
    Level(f32),
    /// The limiter was switched.
    #[args(on)]
    Limit(bool),
}

/// the main output: left and right VU meters, the main fader, the limiter on or off, and the true peak so far.
#[component]
pub fn MasterBus(props: MasterBusProps, cx: Scope<MasterBusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    vu_meter().label(copy::MB_METERS()).channels(split(copy::MB_SIDES())).values(props.levels).readout(copy::MB_READOUT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { MasterBusVariant::Window => VuMeterVariant::Window, MasterBusVariant::Ink => VuMeterVariant::Ink }))
                )
                .child(
                    fader().label(copy::MB_FADER()).value(props.fader).min(-60.0).max(6.0).step(0.5).variant(FaderVariant::Accent).size(Size::Small).on_change(move |v: &f32| cx.emit(MasterBusEvent::Level(*v)))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            mono_readout().label(copy::MB_PEAK()).value(Prop::bind(move || SharedString::from(format!("{:.1}", props.peak.get())))).unit(copy::MB_PEAK_UNIT()).places(5).size(Size::Small)
                        )
                        .child(
                            power_toggle().label(copy::MB_LIMITER()).on(copy::MB_ON()).off(copy::MB_OFF()).checked(props.checked).size(Size::Small).on_change(move |v: &bool| cx.emit(MasterBusEvent::Limit(*v)))
                        )
                )
        })
    })
}
