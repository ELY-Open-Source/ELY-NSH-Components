//! 0686 ProductListAdmin: the catalogue for the shop: a toolbar to add or export, a search over names, and the products as a table of name, price, stock and status that opens a row. (compose bb3b4726)

use ely_nsh_base::{DataTableVariant, IconGlyph, Size, StackVariant, data_table, search_field, stack, toolbar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProductListAdmin`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProductListAdminProps {
    /// Each product: name, SKU, price, stock, status.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Outlined or striped table.
    #[prop(default)]
    pub variant: Prop<ProductListAdminVariant>,
    /// The table's row height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`ProductListAdmin`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProductListAdminVariant {
    /// An outlined table.
    #[default]
    Outline,
    /// A striped table.
    Striped,
}

/// What a [`ProductListAdmin`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProductListAdminEvent {
    /// A product was opened.
    #[args(index)]
    Open(u32),
    /// Add (0), import (1) or export (2) was used.
    #[args(tool)]
    Tool(u32),
}

/// the catalogue for the shop: a toolbar to add or export, a search over names, and the products as a table of name, price, stock and status that opens a row.
#[component]
pub fn ProductListAdmin(props: ProductListAdminProps, cx: Scope<ProductListAdminEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = move || { let q = query.get().to_lowercase(); props.rows.with(|r| r.iter().enumerate().filter(|(_, row)| row.iter().any(|c| c.to_lowercase().contains(&q))).map(|(i, _)| i).collect::<Vec<_>>()) };
            stack().variant(StackVariant::Column)
                .child(
                    toolbar().label(copy::PL_TOOLS()).tools(split(copy::PL_TOOL_NAMES())).glyphs(vec![IconGlyph::Plus, IconGlyph::Upload, IconGlyph::Download]).size(props.size)
                        .on_use(move |i: &u32| cx.emit(ProductListAdminEvent::Tool(*i)))
                )
                .child(
                    search_field().label(copy::PL_SEARCH()).placeholder(copy::PL_PLACEHOLDER()).clear(copy::PL_CLEAR()).on_change(move |q: &String| query.set(q.clone())).on_clear(move || query.set(String::new()))
                )
                .child(
                    data_table().label(copy::PL_TABLE()).columns(split(copy::PL_COLUMNS())).empty(copy::PL_EMPTY()).size(props.size)
                        .rows(Prop::bind(move || props.rows.with(|r| shown().into_iter().map(|i| r[i].clone()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { ProductListAdminVariant::Outline => DataTableVariant::Outline, ProductListAdminVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| if let Some(&at) = shown().get(*i as usize) { cx.emit(ProductListAdminEvent::Open(at as u32)) })
                )
        })
    })
}
