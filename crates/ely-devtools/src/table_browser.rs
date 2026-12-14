//! 1226 TableBrowser: browsing a database: its tables with row counts down the side, and the chosen table's rows to edit in place. (compose 849b3d11)

use ely_nsh_base::{EditableTableEvent, EditableTableVariant, ListVariant, Size, StackVariant, editable_table, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TableBrowser`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TableBrowserProps {
    /// The tables.
    #[prop(default)]
    pub tables: Prop<Vec<SharedString>>,
    /// Each table's row count.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// The chosen table's columns.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// The chosen table's rows.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// A grid or a sheet.
    #[prop(default)]
    pub variant: Prop<TableBrowserVariant>,
}

/// The looks of [`TableBrowser`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TableBrowserVariant {
    /// A grid.
    #[default]
    Grid,
    /// A sheet.
    Sheet,
}

/// What a [`TableBrowser`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TableBrowserEvent {
    /// Another table was opened.
    #[args(table)]
    Table(u32),
    /// A cell was edited.
    #[args(row, column, value)]
    Edit(u32, u32, String),
}

/// browsing a database: its tables with row counts down the side, and the chosen table's rows to edit in place.
#[component]
pub fn TableBrowser(props: TableBrowserProps, cx: Scope<TableBrowserEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            stack().variant(StackVariant::Row)
                .child(
                    list().label(copy::TB_TABLES()).items(props.tables).empty(copy::TB_NONE()).variant(ListVariant::Index).size(Size::Small)
                        .descriptions(Prop::bind(move || props.counts.with(|c| c.iter().map(|n| SharedString::from(copy::TB_ROWS().replace("{n}", &n.to_string()))).collect::<Vec<_>>())))
                        .on_select(move |i: &u32| { at.set(*i); cx.emit(TableBrowserEvent::Table(*i)) })
                )
                .child(
                    editable_table().label(Prop::bind(move || props.tables.with(|t| t.get(at.get() as usize).cloned().unwrap_or_default()))).columns(props.columns).rows(props.rows).edit(copy::TB_EDIT()).invalid(copy::TB_INVALID())
                        .variant(Prop::bind(move || match props.variant.get() { TableBrowserVariant::Grid => EditableTableVariant::Grid, TableBrowserVariant::Sheet => EditableTableVariant::Sheet }))
                        .on_change(move |e: &EditableTableEvent| { let EditableTableEvent::Change(r, c, v) = e; cx.emit(TableBrowserEvent::Edit(*r, *c, v.clone())) })
                )
        })
    })
}
