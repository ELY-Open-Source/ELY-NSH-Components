//! 0646 OrderList: past orders as a table narrowed by status tabs, each row its number, date, total and status; a row opens the order. (compose bb3b4726)

use ely_nsh_base::{DataTableVariant, StackVariant, data_table, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OrderList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OrderListProps {
    /// Each order: number, date, total, status.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each order's tab: 1 to ship, 2 shipped, 3 returned.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Outlined or ledger table.
    #[prop(default)]
    pub variant: Prop<OrderListVariant>,
}

/// The looks of [`OrderList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OrderListVariant {
    /// An outlined table.
    #[default]
    Outline,
    /// A ledger table.
    Ledger,
}

/// What a [`OrderList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OrderListEvent {
    /// An order was opened.
    #[args(index)]
    Open(u32),
}

/// past orders as a table narrowed by status tabs, each row its number, date, total and status; a row opens the order.
#[component]
pub fn OrderList(props: OrderListProps, cx: Scope<OrderListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let tab = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = move || props.states.with(|s| (0..props.rows.with(|r| r.len())).filter(|&i| tab.get() == 0 || s.get(i).copied() == Some(tab.get())).collect::<Vec<_>>());
            let counts = move || props.states.with(|s| (0..4u32).map(|t| SharedString::from(if t == 0 { s.len() } else { s.iter().filter(|&&x| x == t).count() }.to_string())).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::OL_TABS()).items(split(copy::OL_TAB_NAMES())).counts(Prop::bind(counts)).current(Prop::bind(move || tab.get())).on_change(move |i: &u32| tab.set(*i))
                )
                .child(
                    data_table().label(copy::OL_LABEL()).columns(split(copy::OL_COLUMNS())).empty(copy::OL_EMPTY())
                        .rows(Prop::bind(move || props.rows.with(|r| shown().into_iter().map(|i| r[i].clone()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { OrderListVariant::Outline => DataTableVariant::Outline, OrderListVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| if let Some(&at) = shown().get(*i as usize) { cx.emit(OrderListEvent::Open(at as u32)) })
                )
        })
    })
}
