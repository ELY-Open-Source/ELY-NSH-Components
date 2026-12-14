//! 1792 FlightStatus: where a flight stands: its number with a lamp and state word, and its milestones on a rail with the latest marked. (compose f117ead0)

use ely_nsh_base::{HeadingVariant, Size, StackVariant, StatusDotVariant, TimelineVariant, heading, stack, status_dot, timeline};
use nsh_core::prelude::*;

use crate::copy;

const LAMPS: [StatusDotVariant; 6] = [StatusDotVariant::Online, StatusDotVariant::Busy, StatusDotVariant::Online, StatusDotVariant::Idle, StatusDotVariant::Offline, StatusDotVariant::Busy];

/// The props of [`FlightStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FlightStatusProps {
    /// The flight number and route.
    #[prop(default)]
    pub flight: Prop<SharedString>,
    /// 0 on time, 1 delayed, 2 boarding, 3 departed, 4 landed, 5 cancelled.
    #[prop(default)]
    pub status: Prop<u32>,
    /// The milestones.
    #[prop(default)]
    pub events: Prop<Vec<SharedString>>,
    /// Each milestone's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The latest milestone.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Rail or ledger.
    #[prop(default)]
    pub variant: Prop<FlightStatusVariant>,
}

/// The looks of [`FlightStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FlightStatusVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// where a flight stands: its number with a lamp and state word, and its milestones on a rail with the latest marked.
#[component]
pub fn FlightStatus(props: FlightStatusProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.flight).variant(HeadingVariant::Section)
                        )
                        .child(
                            status_dot().label(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::FT_STATES()).into_iter().nth(props.status.get().min(5) as usize).unwrap_or_default()))).variant(Prop::bind(move || LAMPS[props.status.get().min(5) as usize])).size(Size::Large)
                        )
                )
                .child(
                    timeline().label(copy::FT_LABEL()).events(props.events).times(props.times).now(copy::FT_NOW()).current(props.current)
                        .variant(Prop::bind(move || match props.variant.get() { FlightStatusVariant::Rail => TimelineVariant::Rail, FlightStatusVariant::Ledger => TimelineVariant::Ledger }))
                )
        })
    })
}
