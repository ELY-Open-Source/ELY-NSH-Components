//! 0805 ClaimTracker: a claim's progress as stops from filed to paid, claimed, approved and paid amounts as readings, and the messages with the carrier listed. (compose ad5a89da)

use ely_nsh_base::{KpiStripVariant, ListVariant, PanelVariant, StepIndicatorVariant, kpi_strip, list, panel, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ClaimTracker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ClaimTrackerProps {
    /// The claim reference.
    #[prop(default)]
    pub claim: Prop<SharedString>,
    /// Filed, under review, approved or paid.
    #[prop(default)]
    pub stage: Prop<u32>,
    /// Claimed, approved and paid.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The messages, newest first.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// Who sent each, with when.
    #[prop(default)]
    pub senders: Prop<Vec<SharedString>>,
    /// Stops or numbered stops.
    #[prop(default)]
    pub variant: Prop<ClaimTrackerVariant>,
}

/// The looks of [`ClaimTracker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ClaimTrackerVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered stops.
    Numbered,
}

/// What a [`ClaimTracker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClaimTrackerEvent {
    /// A message was opened.
    #[args(message)]
    Open(u32),
}

/// a claim's progress as stops from filed to paid, claimed, approved and paid amounts as readings, and the messages with the carrier listed.
#[component]
pub fn ClaimTracker(props: ClaimTrackerProps, cx: Scope<ClaimTrackerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.claim).meta(copy::CL_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    step_indicator().items(split(copy::CL_STAGES())).value(props.stage).step_label(copy::CL_STEP()).complete(copy::CL_DONE()).current(copy::CL_NOW()).upcoming(copy::CL_NEXT())
                        .variant(Prop::bind(move || match props.variant.get() { ClaimTrackerVariant::Stops => StepIndicatorVariant::Stops, ClaimTrackerVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    kpi_strip().label(copy::CL_AMOUNTS()).items(split(copy::CL_NAMES())).values(props.values).variant(KpiStripVariant::Strip)
                )
                .child(
                    list().label(copy::CL_MESSAGES()).items(props.messages).descriptions(props.senders).empty(copy::CL_NONE()).variant(ListVariant::Rows)
                        .on_select(move |i: &u32| cx.emit(ClaimTrackerEvent::Open(*i)))
                )
        })
    })
}
