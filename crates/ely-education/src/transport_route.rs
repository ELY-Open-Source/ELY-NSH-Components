//! 1024 TransportRoute: a school bus route: the bus number in lit digits, the time to the student's stop, the stops in order with their times and where the bus is now, and a switch for an alert when it is near. (compose 0ca0a536)

use ely_nsh_base::{CountdownVariant, SegmentDisplayVariant, Size, StackVariant, TimelineVariant, countdown, segment_display, stack, switch, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TransportRoute`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TransportRouteProps {
    /// The bus number.
    #[prop(default)]
    pub bus: Prop<SharedString>,
    /// The stops in order.
    #[prop(default)]
    pub stops: Prop<Vec<SharedString>>,
    /// Each stop's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each stop's note.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// The stop the bus is at or leaving.
    #[prop(default)]
    pub current: Prop<u32>,
    /// When it reaches the student's stop, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub arrives: Prop<f64>,
    /// Rail or ledger.
    #[prop(default)]
    pub variant: Prop<TransportRouteVariant>,
}

/// The looks of [`TransportRoute`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TransportRouteVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`TransportRoute`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransportRouteEvent {
    /// A stop was chosen.
    #[args(stop)]
    Stop(u32),
    /// The near alert was switched.
    #[args(on)]
    Alert(bool),
}

/// a school bus route: the bus number in lit digits, the time to the student's stop, the stops in order with their times and where the bus is now, and a switch for an alert when it is near.
#[component]
pub fn TransportRoute(props: TransportRouteProps, cx: Scope<TransportRouteEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::TR_BUS()).value(props.bus).places(3).variant(SegmentDisplayVariant::Led)
                        )
                        .child(
                            countdown().label(copy::TR_ARRIVES()).target(props.arrives).units(split(copy::TR_UNITS())).done(copy::TR_HERE()).variant(CountdownVariant::Inline).size(Size::Small)
                        )
                )
                .child(
                    timeline().label(copy::TR_LABEL()).events(props.stops).times(props.times).details(props.notes).now(copy::TR_NOW()).current(props.current)
                        .variant(Prop::bind(move || match props.variant.get() { TransportRouteVariant::Rail => TimelineVariant::Rail, TransportRouteVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(TransportRouteEvent::Stop(*i)))
                )
                .child(
                    switch().label(copy::TR_ALERT()).hint(copy::TR_ALERT_HINT()).on(copy::TR_ON()).off(copy::TR_OFF()).size(Size::Small).on_change(move |v: &bool| cx.emit(TransportRouteEvent::Alert(*v)))
                )
        })
    })
}
