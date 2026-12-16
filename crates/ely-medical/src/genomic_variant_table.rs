//! 0890 GenomicVariantTable: the variants found in a genetic test: gene, change, zygosity and classification in rows, found by gene, narrowed by class from pathogenic to benign. (compose 7c58d73b)

use ely_nsh_base::{ChipSelectVariant, DataTableVariant, Size, StackVariant, chip_select, data_table, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GenomicVariantTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GenomicVariantTableProps {
    /// Each variant: gene, change, zygosity, class.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Striped or ledger rows.
    #[prop(default)]
    pub variant: Prop<GenomicVariantTableVariant>,
}

/// The looks of [`GenomicVariantTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GenomicVariantTableVariant {
    /// Striped rows.
    #[default]
    Striped,
    /// Ledger rows.
    Ledger,
}

/// What a [`GenomicVariantTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GenomicVariantTableEvent {
    /// A variant was opened, by index in the full list.
    #[args(variant)]
    Open(u32),
}

/// the variants found in a genetic test: gene, change, zygosity and classification in rows, found by gene, narrowed by class from pathogenic to benign.
#[component]
pub fn GenomicVariantTable(props: GenomicVariantTableProps, cx: Scope<GenomicVariantTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let gene = signal(String::new());
            let classes = signal(Vec::<String>::new());
            let keep = move || props.rows.with(|r| (0..r.len()).filter(|i| {
                let g = gene.with(|g| g.trim().to_lowercase());
                (g.is_empty() || r[*i].first().map(|x| x.to_lowercase().contains(&g)).unwrap_or(false)) && classes.with(|c| c.is_empty() || r[*i].get(3).map(|k| c.iter().any(|x| x == k.as_ref())).unwrap_or(false))
            }).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::GV_GENE()).placeholder(copy::GV_PLACEHOLDER()).clear(copy::GV_CLEAR()).size(Size::Small).on_change(move |v: &String| gene.set(v.clone())).on_clear(move || gene.set(String::new()))
                )
                .child(
                    chip_select().label(copy::GV_CLASS()).items(split(copy::GV_CLASSES())).value(Prop::bind(move || classes.with(|c| c.iter().map(|x| SharedString::from(x.clone())).collect::<Vec<_>>()))).on_change(move |v: &Vec<String>| classes.set(v.clone())).variant(ChipSelectVariant::Accent)
                )
                .child(
                    data_table().label(copy::GV_LABEL()).columns(split(copy::GV_COLUMNS())).empty(copy::GV_EMPTY())
                        .rows(Prop::bind(move || { let k = keep(); props.rows.with(|r| k.iter().map(|i| r[*i].clone()).collect::<Vec<_>>()) }))
                        .variant(Prop::bind(move || match props.variant.get() { GenomicVariantTableVariant::Striped => DataTableVariant::Striped, GenomicVariantTableVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(GenomicVariantTableEvent::Open(*at as u32)) } })
                )
        })
    })
}
