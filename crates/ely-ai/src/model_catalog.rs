//! 2584 ModelCatalog: the models to choose from: the input kinds to filter by, a sort, and a table of models with provider, context window and price. (compose 20975926)

use ely_nsh_base::{DataTableVariant, Size, SortMenuEvent, SortMenuVariant, StackVariant, chip_select, data_table, sort_menu, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ModelCatalog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ModelCatalogProps {
    /// Each model: name, provider, context, price.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The input kinds to filter by.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Outline, striped or ledger.
    #[prop(default)]
    pub variant: Prop<ModelCatalogVariant>,
}

/// The looks of [`ModelCatalog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ModelCatalogVariant {
    /// Outline.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`ModelCatalog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ModelCatalogEvent {
    /// A model was opened.
    #[args(model)]
    Open(u32),
    /// Kinds were picked.
    #[args(kinds)]
    Filter(Vec<String>),
    /// The sort changed.
    #[args(key, descending)]
    Sort(u32, bool),
}

/// the models to choose from: the input kinds to filter by, a sort, and a table of models with provider, context window and price.
#[component]
pub fn ModelCatalog(props: ModelCatalogProps, cx: Scope<ModelCatalogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    chip_select().label(copy::MO_KINDS()).items(props.kinds).size(Size::Small).on_change(move |v: &Vec<String>| cx.emit(ModelCatalogEvent::Filter(v.clone())))
                )
                .child(
                    sort_menu().label(copy::MO_SORT()).keys(split(copy::MO_KEYS())).ascending(copy::MO_UP()).descending(copy::MO_DOWN()).trigger(copy::MO_TRIGGER()).variant(SortMenuVariant::Field)
                        .on_change(move |e: &SortMenuEvent| { let SortMenuEvent::Change(k, d) = e; cx.emit(ModelCatalogEvent::Sort(*k, *d)) })
                )
                .child(
                    data_table().label(copy::MO_TITLE()).columns(split(copy::MO_COLUMNS())).rows(props.rows).empty(copy::MO_EMPTY()).sort(copy::MO_COLUMN_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ModelCatalogVariant::Outline => DataTableVariant::Outline, ModelCatalogVariant::Striped => DataTableVariant::Striped, ModelCatalogVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(ModelCatalogEvent::Open(*i)))
                )
        })
    })
}
