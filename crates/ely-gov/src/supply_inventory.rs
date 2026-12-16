//! 2462 SupplyInventory: relief supplies: the warehouse to show, each item's stock, need and gap in a ledger, and stock against need in bars. (compose 5fb7f096)

use ely_nsh_base::{BarChartVariant, DataTableVariant, SegmentedNavVariant, StackVariant, bar_chart, data_table, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SupplyInventory`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SupplyInventoryProps {
    /// The warehouses.
    #[prop(default)]
    pub warehouses: Prop<Vec<SharedString>>,
    /// The warehouse shown.
    #[prop(default)]
    pub warehouse: Prop<u32>,
    /// The supplies.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// Each supply in stock.
    #[prop(default)]
    pub stock: Prop<Vec<f64>>,
    /// Each supply needed.
    #[prop(default)]
    pub need: Prop<Vec<f64>>,
    /// Outline or ledger rows.
    #[prop(default)]
    pub variant: Prop<SupplyInventoryVariant>,
}

/// The looks of [`SupplyInventory`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SupplyInventoryVariant {
    /// Outline rows.
    #[default]
    Outline,
    /// Ledger rows.
    Ledger,
}

/// What a [`SupplyInventory`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SupplyInventoryEvent {
    /// Another warehouse was chosen.
    #[args(warehouse)]
    Warehouse(u32),
    /// A supply was chosen.
    #[args(item)]
    Select(u32),
}

/// relief supplies: the warehouse to show, each item's stock, need and gap in a ledger, and stock against need in bars.
#[component]
pub fn SupplyInventory(props: SupplyInventoryProps, cx: Scope<SupplyInventoryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let num = |v: &Vec<f64>, i: usize| v.get(i).copied().unwrap_or(0.0);
            let rows = move || props.items.with(|it| (0..it.len()).map(|i| { let s = props.stock.with(|v| num(v, i)); let n = props.need.with(|v| num(v, i)); vec![it[i].clone(), SharedString::from(format!("{s:.0}")), SharedString::from(format!("{n:.0}")), SharedString::from(format!("{:.0}", (n - s).max(0.0)))] }).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::SI_WAREHOUSES()).items(props.warehouses).current(props.warehouse).variant(SegmentedNavVariant::Open)
                        .on_change(move |i: &u32| cx.emit(SupplyInventoryEvent::Warehouse(*i)))
                )
                .child(
                    data_table().label(copy::SI_TABLE()).columns(split(copy::SI_COLUMNS())).rows(Prop::bind(rows)).empty(copy::SI_NONE()).sort(copy::SI_SORT())
                        .variant(Prop::bind(move || match props.variant.get() { SupplyInventoryVariant::Outline => DataTableVariant::Outline, SupplyInventoryVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(SupplyInventoryEvent::Select(*i)))
                )
                .child(
                    bar_chart().label(copy::SI_CHART()).series(split(copy::SI_SERIES())).values(Prop::bind(move || vec![props.stock.get(), props.need.get()])).categories(props.items).variant(BarChartVariant::Grouped)
                )
        })
    })
}
