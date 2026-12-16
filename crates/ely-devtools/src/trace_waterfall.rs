//! 1201 TraceWaterfall: one request traced end to end: counts of spans and services with the total time, each span as a bar from its start, and the chosen span's service, start and duration. (compose 82517136)

use ely_nsh_base::{DescriptionListVariant, GanttChartVariant, StackVariant, description_list, gantt_chart, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TraceWaterfall`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TraceWaterfallProps {
    /// The spans, in start order.
    #[prop(default)]
    pub spans: Prop<Vec<SharedString>>,
    /// Each span's service.
    #[prop(default)]
    pub services: Prop<Vec<SharedString>>,
    /// Each span's start in milliseconds from the trace start.
    #[prop(default)]
    pub starts: Prop<Vec<u32>>,
    /// Each span's duration in milliseconds.
    #[prop(default)]
    pub durations: Prop<Vec<u32>>,
    /// Bars or ruled.
    #[prop(default)]
    pub variant: Prop<TraceWaterfallVariant>,
}

/// The looks of [`TraceWaterfall`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TraceWaterfallVariant {
    /// Bars.
    #[default]
    Bars,
    /// Ruled.
    Ruled,
}

/// What a [`TraceWaterfall`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TraceWaterfallEvent {
    /// A span was opened.
    #[args(span)]
    Span(u32),
}

/// one request traced end to end: counts of spans and services with the total time, each span as a bar from its start, and the chosen span's service, start and duration.
#[component]
pub fn TraceWaterfall(props: TraceWaterfallProps, cx: Scope<TraceWaterfallEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let total = move || props.starts.with(|s| props.durations.with(|d| s.iter().zip(d).map(|(a, b)| a + b).max().unwrap_or(0)));
            let ms = |n: u32| SharedString::from(copy::TW_MS().replace("{n}", &n.to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::TW_STATS()).items(split(copy::TW_STAT_NAMES()))
                        .values(Prop::bind(move || vec![SharedString::from(props.spans.with(|s| s.len()).to_string()), SharedString::from(props.services.with(|s| { s.iter().enumerate().filter(|(i, x)| !s[..*i].contains(x)).count() }).to_string()), ms(total())]))
                )
                .child(
                    gantt_chart().label(copy::TW_LABEL()).tasks(props.spans).today(0).marks(split(copy::TW_MARKS())).bar(copy::TW_BAR())
                        .starts(Prop::bind(move || props.starts.with(|s| s.iter().map(|x| x + 1).collect::<Vec<_>>())))
                        .durations(Prop::bind(move || props.durations.with(|d| d.iter().map(|x| *x.max(&1)).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { TraceWaterfallVariant::Bars => GanttChartVariant::Bars, TraceWaterfallVariant::Ruled => GanttChartVariant::Ruled }))
                        .on_select(move |i: &u32| { at.set(*i); cx.emit(TraceWaterfallEvent::Span(*i)) })
                )
                .child(
                    description_list().title(copy::TW_CHOSEN()).terms(split(copy::TW_TERMS())).variant(DescriptionListVariant::Rows)
                        .details(Prop::bind(move || { let i = at.get() as usize; vec![props.services.with(|s| s.get(i).cloned().unwrap_or_default()), ms(props.starts.with(|s| s.get(i).copied().unwrap_or(0))), ms(props.durations.with(|d| d.get(i).copied().unwrap_or(0)))] }))
                )
        })
    })
}
