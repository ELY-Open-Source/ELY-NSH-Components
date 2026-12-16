//! 1829 ExpenseSplit: sharing the trip's costs: what each person paid as bars, what each owes or is owed in a ledger, and a key to settle up. (compose cd2e5442)

use ely_nsh_base::{BarChartVariant, ButtonVariant, DataTableVariant, StackVariant, bar_chart, button, data_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ExpenseSplit`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ExpenseSplitProps {
    /// The people.
    #[prop(default)]
    pub people: Prop<Vec<SharedString>>,
    /// What each paid.
    #[prop(default)]
    pub paid: Prop<Vec<f64>>,
    /// Grouped or stacked bars.
    #[prop(default)]
    pub variant: Prop<ExpenseSplitVariant>,
}

/// The looks of [`ExpenseSplit`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ExpenseSplitVariant {
    /// Grouped bars.
    #[default]
    Grouped,
    /// Stacked bars.
    Stacked,
}

/// What a [`ExpenseSplit`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ExpenseSplitEvent {
    /// Settle up was pressed.
    Settle,
}

/// sharing the trip's costs: what each person paid as bars, what each owes or is owed in a ledger, and a key to settle up.
#[component]
pub fn ExpenseSplit(props: ExpenseSplitProps, cx: Scope<ExpenseSplitEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let balances = move || {
              let paid = props.paid.get();
              let share = if paid.is_empty() { 0.0 } else { paid.iter().sum::<f64>() / paid.len() as f64 };
              props.people.with(|p| p.iter().enumerate().map(|(i, n)| vec![n.clone(), SharedString::from(format!("{:+.2}", paid.get(i).copied().unwrap_or(0.0) - share))]).collect::<Vec<_>>())
            };
            stack().variant(StackVariant::Column)
                .child(
                    bar_chart().label(copy::ES_PAID()).series(split(copy::ES_SERIES())).values(Prop::bind(move || vec![props.paid.get()])).categories(props.people).unit(copy::ES_CURRENCY())
                        .variant(Prop::bind(move || match props.variant.get() { ExpenseSplitVariant::Grouped => BarChartVariant::Grouped, ExpenseSplitVariant::Stacked => BarChartVariant::Stacked }))
                )
                .child(
                    data_table().label(copy::ES_BALANCES()).columns(split(copy::ES_COLUMNS())).rows(Prop::bind(balances)).empty(copy::ES_EMPTY()).sort(copy::ES_SORT()).variant(DataTableVariant::Striped)
                )
                .child(
                    button().label(copy::ES_SETTLE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ExpenseSplitEvent::Settle))
                )
        })
    })
}
