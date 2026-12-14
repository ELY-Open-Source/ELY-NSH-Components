//! 1009 AdmissionsPipeline: applicants on their way in: how many reached each stage as a funnel, a filter by stage, and the applicants at that stage with their programme and date. (compose 0ca0a536)

use ely_nsh_base::{FunnelChartVariant, Size, StackVariant, funnel_chart, list, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AdmissionsPipeline`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AdmissionsPipelineProps {
    /// The stages: applied to enrolled.
    #[prop(default)]
    pub stages: Prop<Vec<SharedString>>,
    /// The applicants.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each applicant's programme and date.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Each applicant's stage.
    #[prop(default)]
    pub at: Prop<Vec<u32>>,
    /// Centred or stepped funnel.
    #[prop(default)]
    pub variant: Prop<AdmissionsPipelineVariant>,
}

/// The looks of [`AdmissionsPipeline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AdmissionsPipelineVariant {
    /// A centred funnel.
    #[default]
    Centered,
    /// A stepped funnel.
    Steps,
}

/// What a [`AdmissionsPipeline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AdmissionsPipelineEvent {
    /// An applicant was opened, by index in the full list.
    #[args(applicant)]
    Open(u32),
}

/// applicants on their way in: how many reached each stage as a funnel, a filter by stage, and the applicants at that stage with their programme and date.
#[component]
pub fn AdmissionsPipeline(props: AdmissionsPipelineProps, cx: Scope<AdmissionsPipelineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let stage = signal(0u32);
            let reached = move || props.stages.with(|s| props.at.with(|a| (0..s.len() as u32).map(|k| a.iter().filter(|x| **x >= k).count() as f64).collect::<Vec<_>>()));
            let keep = move || props.at.with(|a| (0..a.len()).filter(|i| a[*i] == stage.get()).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    funnel_chart().label(copy::AP_FUNNEL()).stages(props.stages).values(Prop::bind(reached)).unit(copy::AP_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { AdmissionsPipelineVariant::Centered => FunnelChartVariant::Centered, AdmissionsPipelineVariant::Steps => FunnelChartVariant::Steps }))
                )
                .child(
                    segmented_nav().label(copy::AP_STAGE()).items(props.stages).current(Prop::bind(move || stage.get())).size(Size::Small)
                        .counts(Prop::bind(move || props.stages.with(|s| props.at.with(|a| (0..s.len() as u32).map(|k| SharedString::from(a.iter().filter(|x| **x == k).count().to_string())).collect::<Vec<_>>()))))
                        .on_change(move |i: &u32| stage.set(*i))
                )
                .child(
                    list().label(copy::AP_LABEL()).empty(copy::AP_EMPTY())
                        .items(Prop::bind(move || { let k = keep(); props.names.with(|n| k.iter().filter_map(|i| n.get(*i).cloned()).collect::<Vec<_>>()) }))
                        .descriptions(Prop::bind(move || { let k = keep(); props.details.with(|d| k.iter().filter_map(|i| d.get(*i).cloned()).collect::<Vec<_>>()) }))
                        .on_select(move |i: &u32| { if let Some(x) = keep().get(*i as usize) { cx.emit(AdmissionsPipelineEvent::Open(*x as u32)) } })
                )
        })
    })
}
