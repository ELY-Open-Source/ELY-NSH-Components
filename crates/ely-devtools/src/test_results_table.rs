//! 1184 TestResultsTable: a test run's results: a donut of passed, failed and skipped, a strip to show one result with its count, and the tests with suite, result and time. (compose 849b3d11)

use ely_nsh_base::{DataTableVariant, PieChartVariant, Size, StackVariant, data_table, pie_chart, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TestResultsTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TestResultsTableProps {
    /// The test names.
    #[prop(default)]
    pub tests: Prop<Vec<SharedString>>,
    /// Each test's suite.
    #[prop(default)]
    pub suites: Prop<Vec<SharedString>>,
    /// Each test: 0 passed, 1 failed, 2 skipped.
    #[prop(default)]
    pub results: Prop<Vec<u32>>,
    /// Each test's time in milliseconds.
    #[prop(default)]
    pub millis: Prop<Vec<f64>>,
    /// A donut or a pie.
    #[prop(default)]
    pub variant: Prop<TestResultsTableVariant>,
}

/// The looks of [`TestResultsTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TestResultsTableVariant {
    /// A donut.
    #[default]
    Donut,
    /// A pie.
    Pie,
}

/// What a [`TestResultsTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TestResultsTableEvent {
    /// A test was opened: its index.
    #[args(test)]
    Open(u32),
}

/// a test run's results: a donut of passed, failed and skipped, a strip to show one result with its count, and the tests with suite, result and time.
#[component]
pub fn TestResultsTable(props: TestResultsTableProps, cx: Scope<TestResultsTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let show = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let tally = move |k: u32| props.results.with(|r| r.iter().filter(|x| (**x).min(2) == k).count());
            let keep = move || props.results.with(|r| r.iter().enumerate().filter(|(_, x)| show.get() == 0 || (**x).min(2) + 1 == show.get()).map(|(i, _)| i).collect::<Vec<_>>());
            let rows = move || props.tests.with(|t| props.suites.with(|s| props.results.with(|r| props.millis.with(|m| keep().into_iter().map(|i| vec![
                t.get(i).cloned().unwrap_or_default(), s.get(i).cloned().unwrap_or_default(),
                SharedString::from(ely_nsh_base::copy::parts(copy::TR_RESULTS()).into_iter().nth(r.get(i).copied().unwrap_or(0).min(2) as usize).unwrap_or_default()),
                SharedString::from(copy::TR_MILLIS().replace("{n}", &format!("{:.0}", m.get(i).copied().unwrap_or(0.0))))]).collect::<Vec<_>>()))));
            stack().variant(StackVariant::Column)
                .child(
                    pie_chart().label(copy::TR_CHART()).slices(split(copy::TR_RESULTS())).unit(copy::TR_UNIT()).total(copy::TR_TOTAL())
                        .values(Prop::bind(move || (0..3).map(|k| tally(k) as f64).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { TestResultsTableVariant::Donut => PieChartVariant::Donut, TestResultsTableVariant::Pie => PieChartVariant::Pie }))
                )
                .child(
                    segmented_nav().label(copy::TR_SHOW()).items(split(copy::TR_VIEWS())).current(Prop::bind(move || show.get())).size(Size::Small)
                        .counts(Prop::bind(move || props.results.with(|r| std::iter::once(r.len()).chain((0..3).map(tally)).map(|n| SharedString::from(n.to_string())).collect::<Vec<_>>())))
                        .on_change(move |i: &u32| show.set(*i))
                )
                .child(
                    data_table().label(copy::TR_LABEL()).columns(split(copy::TR_COLUMNS())).rows(Prop::bind(rows)).empty(copy::TR_EMPTY()).sort(copy::TR_SORT()).variant(DataTableVariant::Striped).size(Size::Small)
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(TestResultsTableEvent::Open(*at as u32)) } })
                )
        })
    })
}
