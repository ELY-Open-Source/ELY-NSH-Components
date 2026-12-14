//! 2218 AssetHierarchy: the plant as a tree: site, area, line and asset nested, each with its kind and state, to open. (compose 0b56c0d9)

use ely_nsh_base::{TreeTableVariant, tree_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AssetHierarchy`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AssetHierarchyProps {
    /// Each node: name, kind, state.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each node's depth.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// A table or an outline.
    #[prop(default)]
    pub variant: Prop<AssetHierarchyVariant>,
}

/// The looks of [`AssetHierarchy`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AssetHierarchyVariant {
    /// A table.
    #[default]
    Table,
    /// An outline.
    Outline,
}

/// What a [`AssetHierarchy`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AssetHierarchyEvent {
    /// A node was opened.
    #[args(node)]
    Open(u32),
}

/// the plant as a tree: site, area, line and asset nested, each with its kind and state, to open.
#[component]
pub fn AssetHierarchy(props: AssetHierarchyProps, cx: Scope<AssetHierarchyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            tree_table().label(copy::AH_TITLE()).columns(split(copy::AH_COLUMNS())).rows(props.rows).depths(props.depths)
                .variant(Prop::bind(move || match props.variant.get() { AssetHierarchyVariant::Table => TreeTableVariant::Table, AssetHierarchyVariant::Outline => TreeTableVariant::Outline }))
                .on_select(move |i: &u32| cx.emit(AssetHierarchyEvent::Open(*i)))
        })
    })
}
