//! 0560 MortgageRateTable: mortgage rates by product: fixed or adjustable picked, rows sorted by rate, APR, points or term. (compose e926d1c2)

use ely_nsh_base::{DataTableVariant, Size, SortDirection, SortMenuEvent, SortMenuVariant, StackVariant, data_table, segmented_control, sort_menu, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MortgageRateTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MortgageRateTableProps {
    /// Product, kind, rate, APR, points and term per product.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Striped or ledger rows.
    #[prop(default)]
    pub variant: Prop<MortgageRateTableVariant>,
}

/// The looks of [`MortgageRateTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MortgageRateTableVariant {
    /// Striped rows.
    #[default]
    Striped,
    /// Ruled ledger rows.
    Ledger,
}

/// What a [`MortgageRateTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MortgageRateTableEvent {
    /// A product was opened, by its index among all rows.
    #[args(index)]
    Select(u32),
}

/// mortgage rates by product: fixed or adjustable picked, rows sorted by rate, APR, points or term.
#[component]
pub fn MortgageRateTable(props: MortgageRateTableProps, cx: Scope<MortgageRateTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let kind = signal(0u32);
            let key = signal(0u32);
            let order = signal(SortDirection::Ascending);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let kept = move || props.rows.with(|r| {
                let mut idx = r.iter().enumerate().filter(|(_, row)| kind.get() == 0 || row.get(1).cloned() == ely_nsh_base::copy::parts(copy::MR_KINDS()).into_iter().nth(kind.get() as usize)).map(|(i, _)| i).collect::<Vec<_>>();
                let cell = |i: usize| r[i].get(key.get() as usize + 2).and_then(|s| s.trim_end_matches('%').parse::<f64>().ok()).unwrap_or_default();
                idx.sort_by(|a, b| cell(*a).total_cmp(&cell(*b)));
                if order.get() == SortDirection::Descending { idx.reverse(); }
                idx
            });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::MR_KIND()).items(split(copy::MR_KINDS())).value(Prop::bind(move || kind.get())).size(Size::Small)
                                .on_change(move |i: &u32| kind.set(*i))
                        )
                        .child(
                            sort_menu().label(copy::MR_SORT()).keys(split(copy::MR_KEYS())).value(Prop::bind(move || key.get())).direction(Prop::bind(move || order.get()))
                                .ascending(copy::MR_UP()).descending(copy::MR_DOWN()).trigger(copy::MR_TRIGGER()).variant(SortMenuVariant::Bare)
                                .on_change(move |e: &SortMenuEvent| { let SortMenuEvent::Change(k, descending) = e; key.set(*k); order.set(if *descending { SortDirection::Descending } else { SortDirection::Ascending }) })
                        )
                )
                .child(
                    data_table().label(copy::MR_TITLE()).columns(split(copy::MR_COLUMNS())).empty(copy::MR_EMPTY())
                        .rows(Prop::bind(move || props.rows.with(|r| kept().into_iter().map(|i| r[i].clone()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { MortgageRateTableVariant::Striped => DataTableVariant::Striped, MortgageRateTableVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(MortgageRateTableEvent::Select(kept().get(*i as usize).copied().unwrap_or_default() as u32)))
                )
        })
    })
}
