//! 0694 CustomerList: the shop's customers as a table narrowed by segment tabs, each with orders, spend and last order; a row opens the customer. (compose bb3b4726)

use ely_nsh_base::{DataTableVariant, StackVariant, TabsVariant, data_table, stack, tabs};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CustomerList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CustomerListProps {
    /// Each customer: name, email, orders, spent, last order.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each customer's segment: 1 new, 2 returning, 3 VIP.
    #[prop(default)]
    pub segments: Prop<Vec<u32>>,
    /// Outlined or striped table.
    #[prop(default)]
    pub variant: Prop<CustomerListVariant>,
}

/// The looks of [`CustomerList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CustomerListVariant {
    /// An outlined table.
    #[default]
    Outline,
    /// A striped table.
    Striped,
}

/// What a [`CustomerList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CustomerListEvent {
    /// A customer was opened.
    #[args(index)]
    Open(u32),
}

/// the shop's customers as a table narrowed by segment tabs, each with orders, spend and last order; a row opens the customer.
#[component]
pub fn CustomerList(props: CustomerListProps, cx: Scope<CustomerListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let tab = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = move || props.segments.with(|s| (0..props.rows.with(|r| r.len())).filter(|&i| tab.get() == 0 || s.get(i).copied() == Some(tab.get())).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    tabs().label(copy::CM_SEGMENTS()).tabs(split(copy::CM_SEGMENT_NAMES())).panels(split(copy::CM_SEGMENT_NOTES())).current(Prop::bind(move || tab.get())).variant(TabsVariant::Underline)
                        .on_change(move |i: &u32| tab.set(*i))
                )
                .child(
                    data_table().label(copy::CM_TABLE()).columns(split(copy::CM_COLUMNS())).empty(copy::CM_EMPTY())
                        .rows(Prop::bind(move || props.rows.with(|r| shown().into_iter().map(|i| r[i].clone()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { CustomerListVariant::Outline => DataTableVariant::Outline, CustomerListVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| if let Some(&at) = shown().get(*i as usize) { cx.emit(CustomerListEvent::Open(at as u32)) })
                )
        })
    })
}
