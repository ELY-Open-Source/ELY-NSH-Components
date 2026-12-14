//! 0566 RateComparisonTable: lenders' rates side by side: each one's APR as a bar, then their rate, fees and terms in columns, the lowest APR marked. (compose 4b766c6f)

use ely_nsh_base::{BarChartVariant, ComparisonVariant, StackVariant, bar_chart, comparison, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RateComparisonTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RateComparisonTableProps {
    /// The lenders.
    #[prop(default)]
    pub lenders: Prop<Vec<SharedString>>,
    /// Each lender's APR, in percent.
    #[prop(default)]
    pub aprs: Prop<Vec<f64>>,
    /// Fees, term and payment per lender, one row per feature.
    #[prop(default)]
    pub features: Prop<Vec<Vec<SharedString>>>,
    /// A table or columns.
    #[prop(default)]
    pub variant: Prop<RateComparisonTableVariant>,
}

/// The looks of [`RateComparisonTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RateComparisonTableVariant {
    /// A table.
    #[default]
    Table,
    /// Columns.
    Columns,
}

/// What a [`RateComparisonTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RateComparisonTableEvent {
    /// A lender was picked.
    #[args(index)]
    Select(u32),
}

/// lenders' rates side by side: each one's APR as a bar, then their rate, fees and terms in columns, the lowest APR marked.
#[component]
pub fn RateComparisonTable(props: RateComparisonTableProps, cx: Scope<RateComparisonTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let best = move || props.aprs.with(|a| a.iter().enumerate().min_by(|x, y| x.1.total_cmp(y.1)).map(|(i, _)| i as u32).unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    bar_chart().label(copy::RA_CHART()).series(split(copy::RA_SERIES())).categories(props.lenders).unit(copy::RA_UNIT()).variant(BarChartVariant::Grouped)
                        .values(Prop::bind(move || vec![props.aprs.get()]))
                )
                .child(
                    comparison().label(copy::RA_TITLE()).products(props.lenders).features(split(copy::RA_FEATURES())).recommended(copy::RA_BEST()).pick(Prop::bind(best))
                        .values(Prop::bind(move || { let mut rows = vec![props.aprs.with(|a| a.iter().map(|v| SharedString::from(format!("{v:.2}%"))).collect::<Vec<_>>())]; rows.extend(props.features.get()); rows }))
                        .variant(Prop::bind(move || match props.variant.get() { RateComparisonTableVariant::Table => ComparisonVariant::Table, RateComparisonTableVariant::Columns => ComparisonVariant::Columns }))
                        .on_select(move |i: &u32| cx.emit(RateComparisonTableEvent::Select(*i)))
                )
        })
    })
}
