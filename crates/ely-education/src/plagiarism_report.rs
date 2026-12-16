//! 0985 PlagiarismReport: how much of a piece matches other sources: the overall match on a meter, the sources with their share as bars, and the text with the matched passage marked when a source is chosen. (compose 06b0671c)

use ely_nsh_base::{BarChartVariant, GaugeChartVariant, HighlightVariant, Size, StackVariant, bar_chart, gauge_chart, highlight, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PlagiarismReport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PlagiarismReportProps {
    /// The share that matches, 0 to 100.
    #[prop(default)]
    pub overall: Prop<f64>,
    /// The matching sources.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// Each source's share of the text.
    #[prop(default)]
    pub shares: Prop<Vec<f64>>,
    /// The submitted text.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The passage each source matches.
    #[prop(default)]
    pub passages: Prop<Vec<SharedString>>,
    /// Filled or underlined marks.
    #[prop(default)]
    pub variant: Prop<PlagiarismReportVariant>,
}

/// The looks of [`PlagiarismReport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PlagiarismReportVariant {
    /// Filled marks.
    #[default]
    Fill,
    /// Underlined marks.
    Underline,
}

/// What a [`PlagiarismReport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PlagiarismReportEvent {
    /// A source was opened.
    #[args(source)]
    Open(u32),
}

/// how much of a piece matches other sources: the overall match on a meter, the sources with their share as bars, and the text with the matched passage marked when a source is chosen.
#[component]
pub fn PlagiarismReport(props: PlagiarismReportProps, cx: Scope<PlagiarismReportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    gauge_chart().label(copy::PL_OVERALL()).value(props.overall).max(100.0).unit(copy::PL_UNIT()).marks(split(copy::PL_MARKS())).variant(GaugeChartVariant::Meter).size(Size::Small)
                )
                .child(
                    bar_chart().label(copy::PL_SOURCES()).series(vec![SharedString::from(copy::PL_SERIES())]).categories(props.sources).values(Prop::bind(move || vec![props.shares.get()])).unit(copy::PL_UNIT()).variant(BarChartVariant::Grouped)
                )
                .child(
                    segmented_control().label(copy::PL_SHOW()).items(props.sources).value(Prop::bind(move || at.get())).size(Size::Small)
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(PlagiarismReportEvent::Open(*i)) })
                )
                .child(
                    highlight().text(props.text).query(Prop::bind(move || props.passages.with(|p| p.get(at.get() as usize).cloned().unwrap_or_default())))
                        .variant(Prop::bind(move || match props.variant.get() { PlagiarismReportVariant::Fill => HighlightVariant::Fill, PlagiarismReportVariant::Underline => HighlightVariant::Underline }))
                )
        })
    })
}
