//! 0741 StockLevelTable: stock on hand per SKU as a table narrowed to all, low or out on a strip and by a search; a row opens the SKU. (compose ad5a89da)

use ely_nsh_base::{DataTableVariant, StackVariant, data_table, search_field, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StockLevelTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StockLevelTableProps {
    /// Each SKU: SKU, product, on hand, reorder point.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each SKU's level: 0 fine, 1 low, 2 out.
    #[prop(default)]
    pub levels: Prop<Vec<u32>>,
    /// Outlined or striped table.
    #[prop(default)]
    pub variant: Prop<StockLevelTableVariant>,
}

/// The looks of [`StockLevelTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StockLevelTableVariant {
    /// An outlined table.
    #[default]
    Outline,
    /// A striped table.
    Striped,
}

/// What a [`StockLevelTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StockLevelTableEvent {
    /// A SKU was opened.
    #[args(sku)]
    Open(u32),
}

/// stock on hand per SKU as a table narrowed to all, low or out on a strip and by a search; a row opens the SKU.
#[component]
pub fn StockLevelTable(props: StockLevelTableProps, cx: Scope<StockLevelTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let level = signal(0u32);
            let query = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = move || props.rows.with(|r| props.levels.with(|l| (0..r.len()).filter(|&i| {
                let lv = l.get(i).copied().unwrap_or_default();
                let fits = match level.get() { 0 => true, 1 => lv == 1, _ => lv == 2 };
                let q = query.get().to_lowercase();
                fits && (q.is_empty() || r[i].iter().take(2).any(|c| c.to_lowercase().contains(&q)))
            }).collect::<Vec<_>>()));
            let counts = move || props.levels.with(|l| vec![l.len(), l.iter().filter(|&&x| x == 1).count(), l.iter().filter(|&&x| x == 2).count()].into_iter().map(|n| SharedString::from(n.to_string())).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::SL_SEARCH()).placeholder(copy::SL_PLACEHOLDER()).clear(copy::SL_CLEAR()).on_change(move |q: &String| query.set(q.clone())).on_clear(move || query.set(String::new()))
                )
                .child(
                    segmented_nav().label(copy::SL_LEVELS()).items(split(copy::SL_LEVEL_NAMES())).counts(Prop::bind(counts)).current(Prop::bind(move || level.get())).on_change(move |i: &u32| level.set(*i))
                )
                .child(
                    data_table().label(copy::SL_LABEL()).columns(split(copy::SL_COLUMNS())).empty(copy::SL_EMPTY())
                        .rows(Prop::bind(move || props.rows.with(|r| shown().into_iter().map(|i| r[i].clone()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { StockLevelTableVariant::Outline => DataTableVariant::Outline, StockLevelTableVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| if let Some(&at) = shown().get(*i as usize) { cx.emit(StockLevelTableEvent::Open(at as u32)) })
                )
        })
    })
}
