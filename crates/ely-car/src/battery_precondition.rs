//! 1702 BatteryPrecondition: warming the battery before a fast charge: a power key, the battery temperature, how warm it is against ready, and when it will be. (compose eaaaed5c)

use ely_nsh_base::{CountdownVariant, MonoReadoutVariant, ProgressRingVariant, Size, StackVariant, countdown, mono_readout, power_toggle, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BatteryPrecondition`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BatteryPreconditionProps {
    /// Warming is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The battery temperature in °C.
    #[prop(default)]
    pub celsius: Prop<f64>,
    /// Ready, 0 to 100.
    #[prop(default)]
    pub ready: Prop<f64>,
    /// When it will be ready, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub until: Prop<f64>,
    /// A ticked or segmented ring.
    #[prop(default)]
    pub variant: Prop<BatteryPreconditionVariant>,
}

/// The looks of [`BatteryPrecondition`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BatteryPreconditionVariant {
    /// A ticked ring.
    #[default]
    Ticks,
    /// A segmented ring.
    Segments,
}

/// What a [`BatteryPrecondition`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BatteryPreconditionEvent {
    /// Warming was switched.
    #[args(on)]
    Change(bool),
}

/// warming the battery before a fast charge: a power key, the battery temperature, how warm it is against ready, and when it will be.
#[component]
pub fn BatteryPrecondition(props: BatteryPreconditionProps, cx: Scope<BatteryPreconditionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    power_toggle().label(copy::BP_LABEL()).on(copy::BP_ON()).off(copy::BP_OFF()).checked(props.checked).on_change(move |v: &bool| cx.emit(BatteryPreconditionEvent::Change(*v)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::BP_TEMP()).value(Prop::bind(move || SharedString::from(format!("{:.0}", props.celsius.get())))).unit(copy::BP_UNIT()).places(3).variant(MonoReadoutVariant::Frame)
                        )
                        .child(
                            progress_ring().label(copy::BP_READY()).value(props.ready).format(copy::BP_PERCENT())
                                .variant(Prop::bind(move || match props.variant.get() { BatteryPreconditionVariant::Ticks => ProgressRingVariant::Ticks, BatteryPreconditionVariant::Segments => ProgressRingVariant::Segments }))
                        )
                )
                .child(
                    countdown().label(copy::BP_UNTIL()).target(props.until).units(split(copy::BP_UNITS())).done(copy::BP_DONE()).variant(CountdownVariant::Inline).size(Size::Small)
                )
        })
    })
}
