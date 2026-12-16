//! 2597 DatasetEditor: a training dataset to edit: the row count, each example's input, ideal output and split in an editable table, and a key to add a row. (compose 20975926)

use ely_nsh_base::{ButtonVariant, EditableTableEvent, EditableTableVariant, HeadingVariant, Size, StackVariant, button, editable_table, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DatasetEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DatasetEditorProps {
    /// Each example: id, input, output, split.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// A grid or a sheet.
    #[prop(default)]
    pub variant: Prop<DatasetEditorVariant>,
}

/// The looks of [`DatasetEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DatasetEditorVariant {
    /// A grid.
    #[default]
    Grid,
    /// A sheet.
    Sheet,
}

/// What a [`DatasetEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DatasetEditorEvent {
    /// A cell was edited.
    #[args(row, column, text)]
    Change(u32, u32, String),
    /// Add row was pressed.
    Add,
}

/// a training dataset to edit: the row count, each example's input, ideal output and split in an editable table, and a key to add a row.
#[component]
pub fn DatasetEditor(props: DatasetEditorProps, cx: Scope<DatasetEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::DE_TITLE()).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || SharedString::from(copy::DE_COUNT().replace("{n}", &props.rows.with(|r| r.len()).to_string()))))
                )
                .child(
                    editable_table().label(copy::DE_TITLE()).columns(split(copy::DE_COLUMNS())).rows(props.rows).edit(copy::DE_EDIT()).invalid(copy::DE_INVALID())
                        .variant(Prop::bind(move || match props.variant.get() { DatasetEditorVariant::Grid => EditableTableVariant::Grid, DatasetEditorVariant::Sheet => EditableTableVariant::Sheet }))
                        .on_change(move |e: &EditableTableEvent| { let EditableTableEvent::Change(r, c, v) = e; cx.emit(DatasetEditorEvent::Change(*r, *c, v.clone())) })
                )
                .child(
                    button().label(copy::DE_ADD()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(DatasetEditorEvent::Add))
                )
        })
    })
}
