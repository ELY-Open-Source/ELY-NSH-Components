//! 0540 PayoutSchedule: when a merchant is paid out: daily, weekly or monthly, a countdown to the next payout and the coming ones on a rail. (compose 4b766c6f)

use ely_nsh_base::{CountdownVariant, PanelVariant, SegmentedControlVariant, Size, TimelineVariant, countdown, panel, segmented_control, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PayoutSchedule`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PayoutScheduleProps {
    /// The cadence: daily, weekly or monthly.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The next payout, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub next: Prop<f64>,
    /// The coming payout dates.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// Each coming payout's amount, as the caller writes it.
    #[prop(default)]
    pub amounts: Prop<Vec<SharedString>>,
    /// A rail or a ledger.
    #[prop(default)]
    pub variant: Prop<PayoutScheduleVariant>,
}

/// The looks of [`PayoutSchedule`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PayoutScheduleVariant {
    /// Stops on a rail.
    #[default]
    Rail,
    /// Ruled rows.
    Ledger,
}

/// What a [`PayoutSchedule`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PayoutScheduleEvent {
    /// Another cadence was chosen.
    #[args(index)]
    Cadence(u32),
}

/// when a merchant is paid out: daily, weekly or monthly, a countdown to the next payout and the coming ones on a rail.
#[component]
pub fn PayoutSchedule(props: PayoutScheduleProps, cx: Scope<PayoutScheduleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let cadence = signal(0u32);
            effect(move || cadence.set(props.value.get()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::PO_TITLE()).variant(PanelVariant::Inset)
                .child(
                    segmented_control().label(copy::PO_CADENCE()).items(split(copy::PO_CADENCES())).value(Prop::bind(move || cadence.get())).variant(SegmentedControlVariant::Solid)
                        .on_change(move |i: &u32| { cadence.set(*i); cx.emit(PayoutScheduleEvent::Cadence(*i)) })
                )
                .child(
                    countdown().label(copy::PO_NEXT()).target(props.next).units(split(copy::PO_UNITS())).done(copy::PO_SENT()).variant(CountdownVariant::Segments).size(Size::Small)
                )
                .child(
                    timeline().label(copy::PO_COMING()).events(props.amounts).times(props.dates).now(copy::PO_NOW()).current(0)
                        .variant(Prop::bind(move || match props.variant.get() { PayoutScheduleVariant::Rail => TimelineVariant::Rail, PayoutScheduleVariant::Ledger => TimelineVariant::Ledger }))
                )
        })
    })
}
