//! 2198 PlcTagTable: PLC tags to read and write: a search over them, and each tag's address, value and quality in a table whose values can be written. (compose 0b56c0d9)

use ely_nsh_base::{EditableTableEvent, EditableTableVariant, Size, StackVariant, editable_table, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PlcTagTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PlcTagTableProps {
    /// Each tag: name, address, value, quality.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// A grid or a sheet.
    #[prop(default)]
    pub variant: Prop<PlcTagTableVariant>,
}

/// The looks of [`PlcTagTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PlcTagTableVariant {
    /// A grid.
    #[default]
    Grid,
    /// A sheet.
    Sheet,
}

/// What a [`PlcTagTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PlcTagTableEvent {
    /// A value was written.
    #[args(row, value)]
    Write(u32, String),
    /// A search was run.
    #[args(query)]
    Search(String),
}

/// PLC tags to read and write: a search over them, and each tag's address, value and quality in a table whose values can be written.
#[component]
pub fn PlcTagTable(props: PlcTagTableProps, cx: Scope<PlcTagTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::PT_SEARCH()).placeholder(copy::PT_HINT()).clear(copy::PT_CLEAR()).size(Size::Small).on_submit(move |v: &String| cx.emit(PlcTagTableEvent::Search(v.clone())))
                )
                .child(
                    editable_table().label(copy::PT_TITLE()).columns(split(copy::PT_COLUMNS())).rows(props.rows).edit(copy::PT_EDIT()).invalid(copy::PT_INVALID())
                        .variant(Prop::bind(move || match props.variant.get() { PlcTagTableVariant::Grid => EditableTableVariant::Grid, PlcTagTableVariant::Sheet => EditableTableVariant::Sheet }))
                        .on_change(move |e: &EditableTableEvent| { let EditableTableEvent::Change(r, _, v) = e; cx.emit(PlcTagTableEvent::Write(*r, v.clone())) })
                )
        })
    })
}
