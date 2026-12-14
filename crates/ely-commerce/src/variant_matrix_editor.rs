//! 0688 VariantMatrixEditor: every colour and size pair of a product as rows of an editable sheet, its SKU, price and stock typed in place. (compose bb3b4726)

use ely_nsh_base::{EditableTableEvent, EditableTableVariant, editable_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VariantMatrixEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VariantMatrixEditorProps {
    /// The colours.
    #[prop(default)]
    pub colors: Prop<Vec<SharedString>>,
    /// The sizes.
    #[prop(default)]
    pub sizes: Prop<Vec<SharedString>>,
    /// Each pair's SKU, price and stock, colour by colour then size by size.
    #[prop(default)]
    pub cells: Prop<Vec<Vec<SharedString>>>,
    /// A grid or a sheet.
    #[prop(default)]
    pub variant: Prop<VariantMatrixEditorVariant>,
}

/// The looks of [`VariantMatrixEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VariantMatrixEditorVariant {
    /// A grid.
    #[default]
    Grid,
    /// A sheet.
    Sheet,
}

/// What a [`VariantMatrixEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VariantMatrixEditorEvent {
    /// A cell was edited.
    #[args(row, column, value)]
    Change(u32, u32, String),
}

/// every colour and size pair of a product as rows of an editable sheet, its SKU, price and stock typed in place.
#[component]
pub fn VariantMatrixEditor(props: VariantMatrixEditorProps, cx: Scope<VariantMatrixEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = move || { let (colors, sizes, cells) = (props.colors.get(), props.sizes.get(), props.cells.get());
                colors.iter().flat_map(|c| sizes.iter().map(move |s| (c.clone(), s.clone()))).enumerate()
                    .map(|(i, (c, s))| std::iter::once(SharedString::from(copy::VM_PAIR().replace("{color}", &c).replace("{size}", &s))).chain(cells.get(i).cloned().unwrap_or_else(|| vec![SharedString::default(); 3])).collect::<Vec<_>>())
                    .collect::<Vec<_>>() };
            editable_table().label(copy::VM_LABEL()).columns(split(copy::VM_COLUMNS())).rows(Prop::bind(rows)).edit(copy::VM_EDIT()).invalid(copy::VM_INVALID())
                .variant(Prop::bind(move || match props.variant.get() { VariantMatrixEditorVariant::Grid => EditableTableVariant::Grid, VariantMatrixEditorVariant::Sheet => EditableTableVariant::Sheet }))
                .on_change(move |e: &EditableTableEvent| { let EditableTableEvent::Change(r, c, v) = e; cx.emit(VariantMatrixEditorEvent::Change(*r, *c, v.clone())) })
        })
    })
}
