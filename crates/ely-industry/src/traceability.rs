//! 2234 Traceability: tracing a unit: its serial to search, each process step it went through with when, and the material lots it was built from. (compose 247baaca)

use ely_nsh_base::{DescriptionListVariant, StackVariant, TimelineVariant, description_list, search_field, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`Traceability`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TraceabilityProps {
    /// The unit's serial.
    #[prop(default)]
    pub serial: Prop<SharedString>,
    /// Each step it went through.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// When each step ran.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each material.
    #[prop(default)]
    pub materials: Prop<Vec<SharedString>>,
    /// Each material's lot.
    #[prop(default)]
    pub lots: Prop<Vec<SharedString>>,
    /// A rail or a ledger.
    #[prop(default)]
    pub variant: Prop<TraceabilityVariant>,
}

/// The looks of [`Traceability`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TraceabilityVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`Traceability`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TraceabilityEvent {
    /// A serial was searched.
    #[args(serial)]
    Search(String),
}

/// tracing a unit: its serial to search, each process step it went through with when, and the material lots it was built from.
#[component]
pub fn Traceability(props: TraceabilityProps, cx: Scope<TraceabilityEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::TC_SEARCH()).value(props.serial).placeholder(copy::TC_HINT()).clear(copy::TC_CLEAR()).on_submit(move |v: &String| cx.emit(TraceabilityEvent::Search(v.clone())))
                )
                .child(
                    timeline().label(copy::TC_ROUTE()).events(props.steps).times(props.times).now(copy::TC_LAST()).current(Prop::bind(move || props.steps.with(|s| s.len().saturating_sub(1)) as u32))
                        .variant(Prop::bind(move || match props.variant.get() { TraceabilityVariant::Rail => TimelineVariant::Rail, TraceabilityVariant::Ledger => TimelineVariant::Ledger }))
                )
                .child(
                    description_list().title(copy::TC_LOTS()).terms(props.materials).details(props.lots).variant(DescriptionListVariant::Rows)
                )
        })
    })
}
