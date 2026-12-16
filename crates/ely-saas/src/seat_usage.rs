//! 1090 SeatUsage: how many paid seats are taken: a gauge of seats in use against the total, the counts of assigned, pending and free seats, and the pending invites. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, GaugeChartVariant, Size, StackVariant, button, gauge_chart, kpi_strip, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SeatUsage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SeatUsageProps {
    /// Seats assigned.
    #[prop(default)]
    pub used: Prop<u32>,
    /// Seats paid for.
    #[prop(default)]
    pub total: Prop<u32>,
    /// Invites not yet accepted, each holding a seat.
    #[prop(default)]
    pub pending: Prop<Vec<SharedString>>,
    /// An arc or a meter.
    #[prop(default)]
    pub variant: Prop<SeatUsageVariant>,
}

/// The looks of [`SeatUsage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SeatUsageVariant {
    /// An arc.
    #[default]
    Arc,
    /// A meter.
    Meter,
}

/// What a [`SeatUsage`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SeatUsageEvent {
    /// More seats were asked for.
    Buy,
    /// A pending invite was chosen to revoke.
    #[args(invite)]
    Revoke(u32),
}

/// how many paid seats are taken: a gauge of seats in use against the total, the counts of assigned, pending and free seats, and the pending invites.
#[component]
pub fn SeatUsage(props: SeatUsageProps, cx: Scope<SeatUsageEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let held = move || props.used.get() + props.pending.with(|p| p.len() as u32);
            stack().variant(StackVariant::Column)
                .child(
                    gauge_chart().label(copy::SQ_GAUGE()).value(Prop::bind(move || held() as f64)).max(Prop::bind(move || props.total.get() as f64)).unit(copy::SQ_UNIT()).marks(split(copy::SQ_MARKS()))
                        .variant(Prop::bind(move || match props.variant.get() { SeatUsageVariant::Arc => GaugeChartVariant::Arc, SeatUsageVariant::Meter => GaugeChartVariant::Meter }))
                )
                .child(
                    kpi_strip().label(copy::SQ_COUNTS()).items(split(copy::SQ_ITEMS()))
                        .values(Prop::bind(move || vec![SharedString::from(props.used.get().to_string()), SharedString::from(props.pending.with(|p| p.len()).to_string()), SharedString::from(props.total.get().saturating_sub(held()).to_string())]))
                )
                .child(
                    list().label(copy::SQ_PENDING()).items(props.pending).empty(copy::SQ_NONE()).size(Size::Small).on_select(move |i: &u32| cx.emit(SeatUsageEvent::Revoke(*i)))
                )
                .child(
                    button().label(copy::SQ_BUY()).variant(ButtonVariant::Primary).on_press(move || cx.emit(SeatUsageEvent::Buy))
                )
        })
    })
}
