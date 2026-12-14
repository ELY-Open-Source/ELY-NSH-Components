//! 2355 BalancingStatus: cell balancing: the spread between the highest and lowest cell, a switch for automatic balancing, a lamp while it runs, and the spread in each module. (compose df1b3680)

use ely_nsh_base::{BarChartVariant, LedIndicatorVariant, MonoReadoutVariant, StackVariant, bar_chart, led_indicator, mono_readout, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BalancingStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BalancingStatusProps {
    /// The spread now, in mV.
    #[prop(default)]
    pub spread: Prop<SharedString>,
    /// Balancing runs.
    #[prop(default)]
    pub running: Prop<bool>,
    /// Automatic balancing is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The modules.
    #[prop(default)]
    pub modules: Prop<Vec<SharedString>>,
    /// Each module's spread, in mV.
    #[prop(default)]
    pub spreads: Prop<Vec<f64>>,
    /// A frame or an LCD.
    #[prop(default)]
    pub variant: Prop<BalancingStatusVariant>,
}

/// The looks of [`BalancingStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BalancingStatusVariant {
    /// A frame.
    #[default]
    Frame,
    /// An LCD.
    Lcd,
}

/// What a [`BalancingStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BalancingStatusEvent {
    /// Automatic balancing was switched.
    #[args(on)]
    Auto(bool),
}

/// cell balancing: the spread between the highest and lowest cell, a switch for automatic balancing, a lamp while it runs, and the spread in each module.
#[component]
pub fn BalancingStatus(props: BalancingStatusProps, cx: Scope<BalancingStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::BL_SPREAD()).value(props.spread).unit(copy::BL_MV()).places(4)
                                .variant(Prop::bind(move || match props.variant.get() { BalancingStatusVariant::Frame => MonoReadoutVariant::Frame, BalancingStatusVariant::Lcd => MonoReadoutVariant::Lcd }))
                        )
                        .child(
                            led_indicator().label(copy::BL_ACTIVE()).lit(props.running).on(copy::BL_RUNNING()).off(copy::BL_IDLE()).variant(LedIndicatorVariant::Signal)
                        )
                )
                .child(
                    switch().label(copy::BL_AUTO()).on(copy::BL_ON()).off(copy::BL_OFF()).checked(props.checked).on_change(move |b: &bool| cx.emit(BalancingStatusEvent::Auto(*b)))
                )
                .child(
                    bar_chart().label(copy::BL_MODULES()).series(split(copy::BL_SERIES())).values(Prop::bind(move || vec![props.spreads.get()])).categories(props.modules).unit(copy::BL_MV()).variant(BarChartVariant::Grouped)
                )
        })
    })
}
