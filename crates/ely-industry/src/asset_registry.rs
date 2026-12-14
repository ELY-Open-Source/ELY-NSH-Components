//! 2204 AssetRegistry: the asset register: how many assets, a search over them, and each asset's tag, name, location and status in a table to open. (compose 0b56c0d9)

use ely_nsh_base::{DataTableVariant, HeadingVariant, StackVariant, data_table, heading, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AssetRegistry`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AssetRegistryProps {
    /// Each asset: tag, name, location, status.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Outline, striped or ledger.
    #[prop(default)]
    pub variant: Prop<AssetRegistryVariant>,
}

/// The looks of [`AssetRegistry`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AssetRegistryVariant {
    /// An outline table.
    #[default]
    Outline,
    /// A striped table.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`AssetRegistry`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AssetRegistryEvent {
    /// An asset was opened.
    #[args(asset)]
    Open(u32),
    /// A search was run.
    #[args(query)]
    Search(String),
}

/// the asset register: how many assets, a search over them, and each asset's tag, name, location and status in a table to open.
#[component]
pub fn AssetRegistry(props: AssetRegistryProps, cx: Scope<AssetRegistryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::AR_TITLE()).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || SharedString::from(copy::AR_COUNT().replace("{n}", &props.rows.with(|r| r.len()).to_string()))))
                )
                .child(
                    search_field().label(copy::AR_SEARCH()).placeholder(copy::AR_HINT()).clear(copy::AR_CLEAR()).on_submit(move |v: &String| cx.emit(AssetRegistryEvent::Search(v.clone())))
                )
                .child(
                    data_table().label(copy::AR_TITLE()).columns(split(copy::AR_COLUMNS())).rows(props.rows).empty(copy::AR_EMPTY()).sort(copy::AR_SORT())
                        .variant(Prop::bind(move || match props.variant.get() { AssetRegistryVariant::Outline => DataTableVariant::Outline, AssetRegistryVariant::Striped => DataTableVariant::Striped, AssetRegistryVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(AssetRegistryEvent::Open(*i)))
                )
        })
    })
}
