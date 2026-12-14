//! 1509 SmartPlug: a smart plug: its power key, the draw now in watts, and the energy used today. (compose 7fde77d6)

use ely_nsh_base::{NumberDisplayVariant, Size, SparklineVariant, StackVariant, number_display, power_toggle, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SmartPlug`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SmartPlugProps {
    /// What is plugged in.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The plug is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The draw now in watts.
    #[prop(default)]
    pub watts: Prop<f64>,
    /// The draw each hour today, in watts.
    #[prop(default)]
    pub today: Prop<Vec<f64>>,
    /// A line or bars.
    #[prop(default)]
    pub variant: Prop<SmartPlugVariant>,
}

/// The looks of [`SmartPlug`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SmartPlugVariant {
    /// A line.
    #[default]
    Line,
    /// Bars.
    Bars,
}

/// What a [`SmartPlug`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SmartPlugEvent {
    /// The plug was switched.
    #[args(on)]
    Power(bool),
}

/// a smart plug: its power key, the draw now in watts, and the energy used today.
#[component]
pub fn SmartPlug(props: SmartPlugProps, cx: Scope<SmartPlugEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    power_toggle().label(props.name).on(copy::SP_ON()).off(copy::SP_OFF()).checked(props.checked).on_change(move |v: &bool| cx.emit(SmartPlugEvent::Power(*v)))
                )
                .child(
                    number_display().label(copy::SP_NOW()).value(props.watts).decimals(1).unit(copy::SP_WATTS()).variant(NumberDisplayVariant::Plain)
                )
                .child(
                    sparkline().label(copy::SP_TODAY()).values(props.today).unit(copy::SP_WATTS()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { SmartPlugVariant::Line => SparklineVariant::Line, SmartPlugVariant::Bars => SparklineVariant::Bars }))
                )
        })
    })
}
