//! 0430 StockScreener: stocks filtered by rules built from fields, comparisons and values, the matches below as they change. (compose b5d59089)

use ely_nsh_base::{DataTableVariant, Size, StackVariant, data_table, query_builder, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StockScreener`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StockScreenerProps {
    /// Symbol, name, price, market cap and P/E per match.
    #[prop(default)]
    pub results: Prop<Vec<Vec<SharedString>>>,
    /// Striped or outline rows.
    #[prop(default)]
    pub variant: Prop<StockScreenerVariant>,
    /// The row height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`StockScreener`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StockScreenerVariant {
    /// Striped rows.
    #[default]
    Striped,
    /// Outlined rows.
    Outline,
}

/// What a [`StockScreener`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StockScreenerEvent {
    /// The rules changed; the query as the builder previews it.
    #[args(query)]
    Query(String),
    /// A match was opened.
    #[args(index)]
    Select(u32),
}

/// stocks filtered by rules built from fields, comparisons and values, the matches below as they change.
#[component]
pub fn StockScreener(props: StockScreenerProps, cx: Scope<StockScreenerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column).size(props.size)
                .child(
                    query_builder().title(copy::SS_TITLE()).fields(split(copy::SS_FIELDS())).operators(split(copy::SS_OPERATORS())).combinators(split(copy::SS_COMBINATORS()))
                        .placeholder(copy::SS_VALUE()).add(copy::SS_ADD()).remove(copy::SS_REMOVE()).preview(copy::SS_PREVIEW())
                        .on_change(move |q: &String| cx.emit(StockScreenerEvent::Query(q.clone())))
                )
                .child(
                    data_table().label(Prop::bind(move || SharedString::from(copy::SS_MATCHES().replace("{n}", &props.results.with(Vec::len).to_string()))))
                        .columns(split(copy::SS_COLUMNS())).rows(props.results).empty(copy::SS_EMPTY()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { StockScreenerVariant::Striped => DataTableVariant::Striped, StockScreenerVariant::Outline => DataTableVariant::Outline }))
                        .on_select(move |i: &u32| cx.emit(StockScreenerEvent::Select(*i)))
                )
        })
    })
}
