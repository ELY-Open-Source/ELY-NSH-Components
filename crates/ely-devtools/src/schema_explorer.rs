//! 1219 SchemaExplorer: the types in a schema: the types down the side, and the chosen type's fields as a table of name, type and note. (compose 82517136)

use ely_nsh_base::{DataTableVariant, ListVariant, Size, StackVariant, data_table, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SchemaExplorer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SchemaExplorerProps {
    /// The type names.
    #[prop(default)]
    pub types: Prop<Vec<SharedString>>,
    /// Each field's type.
    #[prop(default)]
    pub owners: Prop<Vec<u32>>,
    /// The field names.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// Each field's type.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// A note on each field.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// Outline, striped or ledger table.
    #[prop(default)]
    pub variant: Prop<SchemaExplorerVariant>,
}

/// The looks of [`SchemaExplorer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SchemaExplorerVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`SchemaExplorer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SchemaExplorerEvent {
    /// Another type was shown.
    #[args(index)]
    Type(u32),
}

/// the types in a schema: the types down the side, and the chosen type's fields as a table of name, type and note.
#[component]
pub fn SchemaExplorer(props: SchemaExplorerProps, cx: Scope<SchemaExplorerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pick = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            let rows = move || props.owners.with(|o| props.fields.with(|f| props.kinds.with(|k| props.notes.with(|n| (0..f.len()).filter(|i| o.get(*i).copied() == Some(at.get())).map(|i| vec![f[i].clone(), pick(k, i), pick(n, i)]).collect::<Vec<_>>()))));
            stack().variant(StackVariant::Row)
                .child(
                    list().label(copy::SX_TYPES()).items(props.types).empty(copy::SX_NONE()).variant(ListVariant::Index).size(Size::Small)
                        .descriptions(Prop::bind(move || props.types.with(|t| props.owners.with(|o| (0..t.len() as u32).map(|g| SharedString::from(copy::SX_FIELDS().replace("{n}", &o.iter().filter(|x| **x == g).count().to_string()))).collect::<Vec<_>>()))))
                        .on_select(move |i: &u32| { at.set(*i); cx.emit(SchemaExplorerEvent::Type(*i)) })
                )
                .child(
                    data_table().label(copy::SX_LABEL()).columns(split(copy::SX_COLUMNS())).rows(Prop::bind(rows)).empty(copy::SX_EMPTY()).sort(copy::SX_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { SchemaExplorerVariant::Outline => DataTableVariant::Outline, SchemaExplorerVariant::Striped => DataTableVariant::Striped, SchemaExplorerVariant::Ledger => DataTableVariant::Ledger }))
                )
        })
    })
}
