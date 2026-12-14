//! 0891 SampleTracking: where a sample is: its accession, the stage from collected to resulted, and each scan on a rail with time and place. (compose 3d84b62d)

use ely_nsh_base::{PanelVariant, StepIndicatorVariant, TimelineVariant, panel, step_indicator, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SampleTracking`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SampleTrackingProps {
    /// The accession number.
    #[prop(default)]
    pub accession: Prop<SharedString>,
    /// 0 collected, 1 received, 2 processing, 3 resulted.
    #[prop(default)]
    pub stage: Prop<u32>,
    /// Each scan, oldest first.
    #[prop(default)]
    pub scans: Prop<Vec<SharedString>>,
    /// Each scan's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each scan's place.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// Stop or numbered steps.
    #[prop(default)]
    pub variant: Prop<SampleTrackingVariant>,
}

/// The looks of [`SampleTracking`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SampleTrackingVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered steps.
    Numbered,
}

/// where a sample is: its accession, the stage from collected to resulted, and each scan on a rail with time and place.
#[component]
pub fn SampleTracking(props: SampleTrackingProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.accession).variant(PanelVariant::Ruled)
                .child(
                    step_indicator().items(split(copy::ST_STAGES())).value(props.stage).step_label(copy::ST_STEP()).complete(copy::ST_DONE()).current(copy::ST_NOW()).upcoming(copy::ST_NEXT())
                        .variant(Prop::bind(move || match props.variant.get() { SampleTrackingVariant::Stops => StepIndicatorVariant::Stops, SampleTrackingVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    timeline().label(copy::ST_SCANS()).events(props.scans).times(props.times).details(props.places).now(copy::ST_LATEST()).current(Prop::bind(move || props.scans.with(|s| s.len().saturating_sub(1) as u32))).variant(TimelineVariant::Ledger)
                )
        })
    })
}
