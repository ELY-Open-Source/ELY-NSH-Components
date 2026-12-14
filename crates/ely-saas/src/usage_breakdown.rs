//! 1112 UsageBreakdown: what this period's bill is made of: a pie of each product's share and a table of the lines with their amounts; choosing a line marks its slice. (compose 3f0af7ff)

use ely_nsh_base::{DataTableVariant, PieChartVariant, Size, StackVariant, data_table, pie_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`UsageBreakdown`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct UsageBreakdownProps {
    /// The billed products.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// Each product's amount.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// A pie or a donut.
    #[prop(default)]
    pub variant: Prop<UsageBreakdownVariant>,
}

/// The looks of [`UsageBreakdown`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum UsageBreakdownVariant {
    /// A donut.
    #[default]
    Donut,
    /// A pie.
    Pie,
}

/// What a [`UsageBreakdown`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UsageBreakdownEvent {
    /// A line was chosen.
    #[args(item)]
    Select(u32),
}

/// what this period's bill is made of: a pie of each product's share and a table of the lines with their amounts; choosing a line marks its slice.
#[component]
pub fn UsageBreakdown(props: UsageBreakdownProps, cx: Scope<UsageBreakdownEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = move || { let total: f64 = props.values.with(|v| v.iter().sum()); props.items.with(|n| n.iter().enumerate().map(|(i, x)| { let v = props.values.with(|a| a.get(i).copied().unwrap_or(0.0)); vec![x.clone(), SharedString::from(format!("{v:.2} {}", props.currency.get())), SharedString::from(format!("{:.0}%", if total > 0.0 { v / total * 100.0 } else { 0.0 }))] }).collect::<Vec<_>>()) };
            stack().variant(StackVariant::Row)
                .child(
                    pie_chart().label(copy::UB_CHART()).slices(props.items).values(props.values).unit(props.currency).total(copy::UB_TOTAL())
                        .variant(Prop::bind(move || match props.variant.get() { UsageBreakdownVariant::Donut => PieChartVariant::Donut, UsageBreakdownVariant::Pie => PieChartVariant::Pie }))
                )
                .child(
                    data_table().label(copy::UB_LABEL()).columns(split(copy::UB_COLUMNS())).rows(Prop::bind(rows)).empty(copy::UB_EMPTY()).sort(copy::UB_SORT()).variant(DataTableVariant::Ledger).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(UsageBreakdownEvent::Select(*i)))
                )
        })
    })
}
