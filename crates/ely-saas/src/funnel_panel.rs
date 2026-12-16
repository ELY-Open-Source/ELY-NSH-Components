//! 1080 FunnelPanel: a conversion funnel on a panel: the stages narrowing with their counts, the overall rate in the header, and the rate from each stage to the next listed below, split by segment. (compose ffc44666)

use ely_nsh_base::{DescriptionListVariant, FunnelChartVariant, PanelVariant, Size, description_list, funnel_chart, panel, segmented_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FunnelPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FunnelPanelProps {
    /// The stages, first to last.
    #[prop(default)]
    pub stages: Prop<Vec<SharedString>>,
    /// How many reached each stage.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// What is counted.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// A centered funnel or steps.
    #[prop(default)]
    pub variant: Prop<FunnelPanelVariant>,
}

/// The looks of [`FunnelPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FunnelPanelVariant {
    /// A centered funnel.
    #[default]
    Centered,
    /// Steps.
    Steps,
}

/// What a [`FunnelPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FunnelPanelEvent {
    /// Another segment was chosen.
    #[args(segment)]
    Segment(u32),
}

/// a conversion funnel on a panel: the stages narrowing with their counts, the overall rate in the header, and the rate from each stage to the next listed below, split by segment.
#[component]
pub fn FunnelPanel(props: FunnelPanelProps, cx: Scope<FunnelPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let segment = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rate = |a: f64, b: f64| SharedString::from(format!("{:.1}%", if a > 0.0 { b / a * 100.0 } else { 0.0 }));
            panel().title(copy::FN_TITLE()).variant(PanelVariant::Ruled)
                .meta(Prop::bind(move || props.values.with(|v| rate(v.first().copied().unwrap_or(0.0), v.last().copied().unwrap_or(0.0)))))
                .child(
                    segmented_control().label(copy::FN_SEGMENT()).items(split(copy::FN_SEGMENTS())).value(Prop::bind(move || segment.get())).size(Size::Small)
                        .on_change(move |i: &u32| { segment.set(*i); cx.emit(FunnelPanelEvent::Segment(*i)) })
                )
                .child(
                    funnel_chart().label(copy::FN_CHART()).stages(props.stages).values(props.values).unit(props.unit)
                        .variant(Prop::bind(move || match props.variant.get() { FunnelPanelVariant::Centered => FunnelChartVariant::Centered, FunnelPanelVariant::Steps => FunnelChartVariant::Steps }))
                )
                .child(
                    description_list().title(copy::FN_STEPS()).variant(DescriptionListVariant::Rows)
                        .terms(Prop::bind(move || props.stages.with(|s| s.iter().skip(1).cloned().collect::<Vec<_>>())))
                        .details(Prop::bind(move || props.values.with(|v| v.windows(2).map(|w| rate(w[0], w[1])).collect::<Vec<_>>())))
                )
        })
    })
}
