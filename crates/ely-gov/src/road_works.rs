//! 2483 RoadWorks: road works: a notice of works closing roads now, and every job on a timeline with its dates and detour. (compose 13cd6e1b)

use ely_nsh_base::{AlertVariant, StackVariant, TimelineVariant, alert, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RoadWorks`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RoadWorksProps {
    /// The jobs.
    #[prop(default)]
    pub works: Prop<Vec<SharedString>>,
    /// Each job's dates.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// Each job's detour.
    #[prop(default)]
    pub detours: Prop<Vec<SharedString>>,
    /// The job under way.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Roads closed now.
    #[prop(default)]
    pub closures: Prop<u32>,
    /// A rail or a ledger.
    #[prop(default)]
    pub variant: Prop<RoadWorksVariant>,
}

/// The looks of [`RoadWorks`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RoadWorksVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`RoadWorks`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RoadWorksEvent {
    /// A job was chosen.
    #[args(job)]
    Select(u32),
    /// Detours were asked for.
    Detours,
}

/// road works: a notice of works closing roads now, and every job on a timeline with its dates and detour.
#[component]
pub fn RoadWorks(props: RoadWorksProps, cx: Scope<RoadWorksEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    alert().title(Prop::bind(move || SharedString::from(copy::RW_CLOSED().replace("{n}", &props.closures.get().to_string())))).body(copy::RW_BODY()).action(copy::RW_DETOURS())
                        .variant(Prop::bind(move || if props.closures.get() > 0 { AlertVariant::Warning } else { AlertVariant::Info }))
                        .on_action(move || cx.emit(RoadWorksEvent::Detours))
                )
                .child(
                    timeline().label(copy::RW_JOBS()).events(props.works).times(props.dates).details(props.detours).now(copy::RW_NOW()).current(props.current)
                        .variant(Prop::bind(move || match props.variant.get() { RoadWorksVariant::Rail => TimelineVariant::Rail, RoadWorksVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(RoadWorksEvent::Select(*i)))
                )
        })
    })
}
