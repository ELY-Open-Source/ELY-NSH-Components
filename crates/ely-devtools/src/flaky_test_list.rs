//! 1185 FlakyTestList: tests that pass and fail at random: their flake rates as bars, the tests with rate and last flake, and a confirm to quarantine the chosen one. (compose 82517136)

use ely_nsh_base::{BarChartVariant, InlineConfirmVariant, ListVariant, Size, StackVariant, bar_chart, inline_confirm, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FlakyTestList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FlakyTestListProps {
    /// The flaky tests, worst first.
    #[prop(default)]
    pub tests: Prop<Vec<SharedString>>,
    /// Each test's flake rate in percent.
    #[prop(default)]
    pub rates: Prop<Vec<f64>>,
    /// When each last flaked.
    #[prop(default)]
    pub lasts: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<FlakyTestListVariant>,
}

/// The looks of [`FlakyTestList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FlakyTestListVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`FlakyTestList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FlakyTestListEvent {
    /// A test was quarantined: its index.
    #[args(test)]
    Quarantine(u32),
}

/// tests that pass and fail at random: their flake rates as bars, the tests with rate and last flake, and a confirm to quarantine the chosen one.
#[component]
pub fn FlakyTestList(props: FlakyTestListProps, cx: Scope<FlakyTestListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let name = move || props.tests.with(|t| t.get(at.get() as usize).cloned().unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    bar_chart().label(copy::FL_CHART()).series(vec![SharedString::from(copy::FL_RATE())]).categories(props.tests).unit(copy::FL_UNIT()).variant(BarChartVariant::Grouped)
                        .values(Prop::bind(move || vec![props.rates.get()]))
                )
                .child(
                    list().label(copy::FL_LABEL()).items(props.tests).empty(copy::FL_NONE()).size(Size::Small)
                        .descriptions(Prop::bind(move || props.rates.with(|r| props.lasts.with(|l| r.iter().enumerate().map(|(i, x)| SharedString::from(copy::FL_LINE().replace("{rate}", &format!("{x:.1}")).replace("{last}", &l.get(i).cloned().unwrap_or_default()))).collect::<Vec<_>>()))))
                        .variant(Prop::bind(move || match props.variant.get() { FlakyTestListVariant::Rows => ListVariant::Rows, FlakyTestListVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| at.set(*i))
                )
                .child(
                    inline_confirm().prompt(copy::FL_ASK()).confirm(copy::FL_YES()).cancel(copy::FL_NO()).done(copy::FL_DONE()).variant(InlineConfirmVariant::Danger).size(Size::Small)
                        .action(Prop::bind(move || SharedString::from(copy::FL_QUARANTINE().replace("{name}", &name()))))
                        .on_confirm(move || cx.emit(FlakyTestListEvent::Quarantine(at.get())))
                )
        })
    })
}
