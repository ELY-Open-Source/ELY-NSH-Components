//! 2588 EvalSuiteList: the eval suites: each suite with its cases, its scores over recent runs as a trace, and a key to run it. (compose 20975926)

use ely_nsh_base::{ButtonVariant, HeadingVariant, Size, SparklineVariant, StackVariant, button, heading, label, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EvalSuiteList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EvalSuiteListProps {
    /// Each suite.
    #[prop(default)]
    pub suites: Prop<Vec<SharedString>>,
    /// Each suite's case count.
    #[prop(default)]
    pub cases: Prop<Vec<SharedString>>,
    /// Each suite's recent scores.
    #[prop(default)]
    pub trends: Prop<Vec<Vec<f64>>>,
    /// A line or bars.
    #[prop(default)]
    pub variant: Prop<EvalSuiteListVariant>,
}

/// The looks of [`EvalSuiteList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EvalSuiteListVariant {
    /// A line.
    #[default]
    Line,
    /// Bars.
    Bars,
}

/// What a [`EvalSuiteList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EvalSuiteListEvent {
    /// A suite was run.
    #[args(suite)]
    Run(u32),
}

/// the eval suites: each suite with its cases, its scores over recent runs as a trace, and a key to run it.
#[component]
pub fn EvalSuiteList(props: EvalSuiteListProps, cx: Scope<EvalSuiteListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.suites.get().into_iter().enumerate().map(move |(i, s)|
              stack().variant(StackVariant::Row)
                .child(label().text(s.clone()).note(props.cases.with(|c| c.get(i).cloned().unwrap_or_default())))
                .child(sparkline().label(s).values(props.trends.with(|t| t.get(i).cloned().unwrap_or_default())).unit(copy::ES_UNIT()).size(Size::Small)
                  .variant(match props.variant.get() { EvalSuiteListVariant::Line => SparklineVariant::Line, EvalSuiteListVariant::Bars => SparklineVariant::Bars }))
                .child(button().label(copy::ES_RUN()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(EvalSuiteListEvent::Run(i as u32)))).into_element()).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::ES_TITLE()).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || SharedString::from(props.suites.with(|s| s.len()).to_string())))
                )
                .child(
                    rows
                )
        })
    })
}
