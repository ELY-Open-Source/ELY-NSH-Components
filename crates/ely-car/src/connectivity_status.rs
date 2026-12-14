//! 1727 ConnectivityStatus: the car's connection: signal bars, whether it is online, the network and data used, and a switch for the hotspot. (compose eaaaed5c)

use ely_nsh_base::{KpiStripVariant, SignalBarsVariant, StackVariant, StatusDotVariant, kpi_strip, signal_bars, stack, status_dot, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ConnectivityStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ConnectivityStatusProps {
    /// The signal, 0 to 5 bars.
    #[prop(default)]
    pub bars: Prop<u32>,
    /// The car is online.
    #[prop(default)]
    pub connected: Prop<bool>,
    /// The network and data used, as shown.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The hotspot is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Signal or ink bars.
    #[prop(default)]
    pub variant: Prop<ConnectivityStatusVariant>,
}

/// The looks of [`ConnectivityStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ConnectivityStatusVariant {
    /// Signal bars.
    #[default]
    Signal,
    /// Ink bars.
    Ink,
}

/// What a [`ConnectivityStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConnectivityStatusEvent {
    /// The hotspot was switched.
    #[args(on)]
    Hotspot(bool),
}

/// the car's connection: signal bars, whether it is online, the network and data used, and a switch for the hotspot.
#[component]
pub fn ConnectivityStatus(props: ConnectivityStatusProps, cx: Scope<ConnectivityStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            signal_bars().label(copy::CN_SIGNAL()).value(props.bars).total(5).labels(split(copy::CN_BARS()))
                                .variant(Prop::bind(move || match props.variant.get() { ConnectivityStatusVariant::Signal => SignalBarsVariant::Signal, ConnectivityStatusVariant::Ink => SignalBarsVariant::Ink }))
                        )
                        .child(
                            status_dot().label(Prop::bind(move || SharedString::from(if props.connected.get() { copy::CN_ONLINE() } else { copy::CN_OFFLINE() }))).variant(Prop::bind(move || if props.connected.get() { StatusDotVariant::Online } else { StatusDotVariant::Offline }))
                        )
                )
                .child(
                    kpi_strip().label(copy::CN_LABEL()).items(split(copy::CN_ITEMS())).values(props.values).variant(KpiStripVariant::Strip)
                )
                .child(
                    switch().label(copy::CN_HOTSPOT()).on(copy::CN_ON()).off(copy::CN_OFF()).checked(props.checked).on_change(move |v: &bool| cx.emit(ConnectivityStatusEvent::Hotspot(*v)))
                )
        })
    })
}
