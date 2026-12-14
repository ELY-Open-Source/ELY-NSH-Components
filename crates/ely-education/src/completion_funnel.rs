//! 1033 CompletionFunnel: how far learners get through a course: enrolled, started, halfway, finished and certified as a funnel, the completion rate, and where learners left, module by module. (compose 0ca0a536)

use ely_nsh_base::{BarChartVariant, FunnelChartVariant, GaugeChartVariant, Size, StackVariant, bar_chart, funnel_chart, gauge_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CompletionFunnel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CompletionFunnelProps {
    /// The stages.
    #[prop(default)]
    pub stages: Prop<Vec<SharedString>>,
    /// Learners at each stage.
    #[prop(default)]
    pub counts: Prop<Vec<f64>>,
    /// The modules.
    #[prop(default)]
    pub modules: Prop<Vec<SharedString>>,
    /// Learners who left in each module.
    #[prop(default)]
    pub left: Prop<Vec<f64>>,
    /// Centred or stepped funnel.
    #[prop(default)]
    pub variant: Prop<CompletionFunnelVariant>,
}

/// The looks of [`CompletionFunnel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CompletionFunnelVariant {
    /// Centred.
    #[default]
    Centered,
    /// Stepped.
    Steps,
}

/// What a [`CompletionFunnel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CompletionFunnelEvent {
    /// A module's bar was hovered.
    #[args(module)]
    Module(u32),
}

/// how far learners get through a course: enrolled, started, halfway, finished and certified as a funnel, the completion rate, and where learners left, module by module.
#[component]
pub fn CompletionFunnel(props: CompletionFunnelProps, cx: Scope<CompletionFunnelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rate = move || props.counts.with(|c| match (c.first(), c.last()) { (Some(a), Some(b)) if *a > 0.0 => b / a * 100.0, _ => 0.0 });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            funnel_chart().label(copy::CF2_FUNNEL()).stages(props.stages).values(props.counts).unit(copy::CF2_UNIT())
                                .variant(Prop::bind(move || match props.variant.get() { CompletionFunnelVariant::Centered => FunnelChartVariant::Centered, CompletionFunnelVariant::Steps => FunnelChartVariant::Steps }))
                        )
                        .child(
                            gauge_chart().label(copy::CF2_RATE()).value(Prop::bind(rate)).max(100.0).unit(copy::CF2_PERCENT()).variant(GaugeChartVariant::Arc).size(Size::Small)
                        )
                )
                .child(
                    bar_chart().label(copy::CF2_LEFT()).series(vec![SharedString::from(copy::CF2_SERIES())]).categories(props.modules).values(Prop::bind(move || vec![props.left.get()])).unit(copy::CF2_UNIT()).variant(BarChartVariant::Grouped)
                        .on_hover(move |i: &Option<u32>| { if let Some(i) = i { cx.emit(CompletionFunnelEvent::Module(*i)) } })
                )
        })
    })
}
