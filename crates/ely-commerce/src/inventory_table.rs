//! 0689 InventoryTable: stock by product as a ledger sheet that edits in place, a switch narrowing it to the lines at or under their reorder point. (compose bb3b4726)

use ely_nsh_base::{SpreadsheetGridEvent, SpreadsheetGridVariant, StackVariant, spreadsheet_grid, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InventoryTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InventoryTableProps {
    /// Each line: product, SKU, on hand, reorder point.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// A grid or ledger sheet.
    #[prop(default)]
    pub variant: Prop<InventoryTableVariant>,
}

/// The looks of [`InventoryTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InventoryTableVariant {
    /// A grid.
    #[default]
    Grid,
    /// A ledger.
    Ledger,
}

/// What a [`InventoryTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InventoryTableEvent {
    /// A cell was edited.
    #[args(row, column, value)]
    Edit(u32, u32, String),
}

/// stock by product as a ledger sheet that edits in place, a switch narrowing it to the lines at or under their reorder point.
#[component]
pub fn InventoryTable(props: InventoryTableProps, cx: Scope<InventoryTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let low = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let num = |c: Option<&SharedString>| c.and_then(|s| s.parse::<f64>().ok()).unwrap_or_default();
            let shown = move || props.rows.with(|r| r.iter().enumerate().filter(|(_, row)| !low.get() || num(row.get(2)) <= num(row.get(3))).map(|(i, _)| i).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    switch().label(copy::IN_LOW()).hint(copy::IN_LOW_HINT()).on(copy::IN_ON()).off(copy::IN_OFF()).checked(Prop::bind(move || low.get())).on_change(move |v: &bool| low.set(*v))
                )
                .child(
                    spreadsheet_grid().label(copy::IN_LABEL()).columns(split(copy::IN_COLUMNS())).labels(split(copy::IN_WORDS()))
                        .rows(Prop::bind(move || props.rows.with(|r| shown().into_iter().map(|i| r[i].clone()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { InventoryTableVariant::Grid => SpreadsheetGridVariant::Grid, InventoryTableVariant::Ledger => SpreadsheetGridVariant::Ledger }))
                        .on_edit(move |e: &SpreadsheetGridEvent| if let SpreadsheetGridEvent::Edit(r, c, v) = e { if let Some(&at) = shown().get(*r as usize) { cx.emit(InventoryTableEvent::Edit(at as u32, *c, v.clone())) } })
                )
        })
    })
}
