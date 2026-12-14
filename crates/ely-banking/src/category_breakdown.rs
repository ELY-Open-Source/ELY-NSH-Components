//! 0480 CategoryBreakdown: spending by category as a donut with the total in its hole, and a table of each category's amount and share. (compose 4b766c6f)

use ely_nsh_base::{DataTableVariant, PieChartVariant, Size, StackVariant, data_table, pie_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CategoryBreakdown`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CategoryBreakdownProps {
    /// The category names.
    #[prop(default)]
    pub categories: Prop<Vec<SharedString>>,
    /// Spent in each category.
    #[prop(default)]
    pub amounts: Prop<Vec<f64>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Donut or pie.
    #[prop(default)]
    pub variant: Prop<CategoryBreakdownVariant>,
}

/// The looks of [`CategoryBreakdown`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CategoryBreakdownVariant {
    /// A ring with the total inside.
    #[default]
    Donut,
    /// A full pie.
    Pie,
}

/// spending by category as a donut with the total in its hole, and a table of each category's amount and share.
#[component]
pub fn CategoryBreakdown(props: CategoryBreakdownProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = move || props.amounts.with(|a| {
                let total: f64 = a.iter().sum();
                props.categories.with(|c| c.iter().zip(a).map(|(name, v)| vec![name.clone(), format!("{v:.2}").into(), format!("{:.0}%", if total > 0.0 { v / total * 100.0 } else { 0.0 }).into()]).collect::<Vec<_>>())
            });
            stack().variant(StackVariant::Fold)
                .child(
                    pie_chart().label(copy::CB_TITLE()).slices(props.categories).values(props.amounts).unit(props.currency).total(copy::CB_TOTAL())
                        .variant(Prop::bind(move || match props.variant.get() { CategoryBreakdownVariant::Donut => PieChartVariant::Donut, CategoryBreakdownVariant::Pie => PieChartVariant::Pie }))
                )
                .child(
                    data_table().label(copy::CB_TABLE()).columns(split(copy::CB_COLUMNS())).rows(Prop::bind(rows)).empty(copy::CB_EMPTY()).variant(DataTableVariant::Ledger).size(Size::Small)
                )
        })
    })
}
