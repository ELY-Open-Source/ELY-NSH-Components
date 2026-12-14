//! 0758 InventoryValuation: what the stock is worth under the costing method picked on a segment: the total big, each category's share as tiles, and the figures by category in a table. (compose ad5a89da)

use ely_nsh_base::{DataTableVariant, Size, StackVariant, TreemapVariant, data_table, number_display, segmented_control, stack, treemap};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InventoryValuation`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InventoryValuationProps {
    /// The product categories.
    #[prop(default)]
    pub categories: Prop<Vec<SharedString>>,
    /// Each category's value under FIFO, weighted average and standard cost.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Filled or outlined tiles.
    #[prop(default)]
    pub variant: Prop<InventoryValuationVariant>,
}

/// The looks of [`InventoryValuation`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InventoryValuationVariant {
    /// Filled tiles.
    #[default]
    Tiles,
    /// Outlined tiles.
    Outline,
}

/// What a [`InventoryValuation`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InventoryValuationEvent {
    /// The costing method changed.
    #[args(method)]
    Method(u32),
}

/// what the stock is worth under the costing method picked on a segment: the total big, each category's share as tiles, and the figures by category in a table.
#[component]
pub fn InventoryValuation(props: InventoryValuationProps, cx: Scope<InventoryValuationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let method = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let now = move || props.values.with(|v| v.iter().map(|r| r.get(method.get() as usize).copied().unwrap_or_default()).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::IV_METHOD()).items(split(copy::IV_METHODS())).value(Prop::bind(move || method.get())).on_change(move |i: &u32| { method.set(*i); cx.emit(InventoryValuationEvent::Method(*i)) })
                )
                .child(
                    number_display().label(copy::IV_TOTAL()).value(Prop::bind(move || now().iter().sum::<f64>())).decimals(2).unit(props.currency).size(Size::Large)
                )
                .child(
                    treemap().label(copy::IV_SHARE()).items(props.categories).values(Prop::bind(now)).unit(props.currency)
                        .variant(Prop::bind(move || match props.variant.get() { InventoryValuationVariant::Tiles => TreemapVariant::Tiles, InventoryValuationVariant::Outline => TreemapVariant::Outline }))
                )
                .child(
                    data_table().label(copy::IV_TABLE()).columns(split(copy::IV_COLUMNS())).empty(copy::IV_EMPTY()).variant(DataTableVariant::Ledger).size(Size::Small)
                        .rows(Prop::bind(move || props.categories.with(|c| props.values.with(|v| c.iter().enumerate().map(|(i, name)| std::iter::once(name.clone()).chain(v.get(i).cloned().unwrap_or_default().into_iter().map(|x| SharedString::from(format!("{x:.2}")))).collect::<Vec<_>>()).collect::<Vec<_>>()))))
                )
        })
    })
}
