//! 2388 ServiceRequest: service requests: open and closed requests with counts, where the chosen request stands, and a key to start a new one. (compose df1b3680)

use ely_nsh_base::{ButtonVariant, SegmentedNavVariant, StackVariant, TimelineVariant, button, segmented_nav, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ServiceRequest`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ServiceRequestProps {
    /// Open and closed requests.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// The chosen request's steps.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// When each step happened.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The step it is at.
    #[prop(default)]
    pub current: Prop<u32>,
    /// A rail or a ledger.
    #[prop(default)]
    pub variant: Prop<ServiceRequestVariant>,
}

/// The looks of [`ServiceRequest`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ServiceRequestVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`ServiceRequest`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ServiceRequestEvent {
    /// Open or closed was chosen.
    #[args(view)]
    View(u32),
    /// New request was pressed.
    New,
}

/// service requests: open and closed requests with counts, where the chosen request stands, and a key to start a new one.
#[component]
pub fn ServiceRequest(props: ServiceRequestProps, cx: Scope<ServiceRequestEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::SR_VIEWS()).items(split(copy::SR_TABS())).counts(props.counts).current(0).variant(SegmentedNavVariant::Open)
                        .on_change(move |i: &u32| cx.emit(ServiceRequestEvent::View(*i)))
                )
                .child(
                    timeline().label(copy::SR_PROGRESS()).events(props.steps).times(props.times).now(copy::SR_NOW()).current(props.current)
                        .variant(Prop::bind(move || match props.variant.get() { ServiceRequestVariant::Rail => TimelineVariant::Rail, ServiceRequestVariant::Ledger => TimelineVariant::Ledger }))
                )
                .child(
                    button().label(copy::SR_NEW()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ServiceRequestEvent::New))
                )
        })
    })
}
