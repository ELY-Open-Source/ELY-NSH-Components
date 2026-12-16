//! 2561 RunSummaryCard: a finished run: its title and outcome, the steps, tool calls, tokens, cost and time, a summary, and a key to open the full log. (compose 20975926)

use ely_nsh_base::{ButtonVariant, HeadingVariant, KpiStripVariant, Size, StackVariant, TextVariant, button, heading, kpi_strip, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RunSummaryCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RunSummaryCardProps {
    /// The run.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// How it ended.
    #[prop(default)]
    pub outcome: Prop<SharedString>,
    /// Steps, tool calls, tokens, cost and time.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// What it did.
    #[prop(default)]
    pub summary: Prop<SharedString>,
    /// A strip or ink.
    #[prop(default)]
    pub variant: Prop<RunSummaryCardVariant>,
}

/// The looks of [`RunSummaryCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RunSummaryCardVariant {
    /// A strip.
    #[default]
    Strip,
    /// Ink.
    Ink,
}

/// What a [`RunSummaryCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RunSummaryCardEvent {
    /// The log was opened.
    Open,
}

/// a finished run: its title and outcome, the steps, tool calls, tokens, cost and time, a summary, and a key to open the full log.
#[component]
pub fn RunSummaryCard(props: RunSummaryCardProps, cx: Scope<RunSummaryCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.title).index(props.outcome).variant(HeadingVariant::Section)
                )
                .child(
                    kpi_strip().label(copy::RS_FIGURES()).items(split(copy::RS_TERMS())).values(props.figures)
                        .variant(Prop::bind(move || match props.variant.get() { RunSummaryCardVariant::Strip => KpiStripVariant::Strip, RunSummaryCardVariant::Ink => KpiStripVariant::Ink }))
                )
                .child(
                    text().text(props.summary).variant(TextVariant::Body)
                )
                .child(
                    button().label(copy::RS_OPEN()).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(RunSummaryCardEvent::Open))
                )
        })
    })
}
