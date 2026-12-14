//! 0597 ProductSpecsTable: a product's specifications in groups chosen on a strip, each group's specs as term and value pairs. (compose bb3b4726)

use ely_nsh_base::{DescriptionListVariant, StackVariant, description_list, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProductSpecsTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProductSpecsTableProps {
    /// The group names.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// How many specs each group holds, in order.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// Every spec's name, group after group.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Every spec's value, in the same order.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<ProductSpecsTableVariant>,
}

/// The looks of [`ProductSpecsTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProductSpecsTableVariant {
    /// Specs in rows.
    #[default]
    Rows,
    /// Specs in cells.
    Cells,
}

/// a product's specifications in groups chosen on a strip, each group's specs as term and value pairs.
#[component]
pub fn ProductSpecsTable(props: ProductSpecsTableProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let group = signal(0u32);
            let slice = move |all: Vec<SharedString>| {
                let counts = props.counts.get();
                let g = group.get() as usize;
                let start: u32 = counts.iter().take(g).sum();
                all.into_iter().skip(start as usize).take(counts.get(g).copied().unwrap_or_default() as usize).collect::<Vec<_>>()
            };
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::ST_GROUPS()).items(props.groups).current(Prop::bind(move || group.get())).on_change(move |i: &u32| group.set(*i))
                )
                .child(
                    description_list().title(Prop::bind(move || props.groups.with(|g| g.get(group.get() as usize).cloned().unwrap_or_default())))
                        .terms(Prop::bind(move || slice(props.terms.get()))).details(Prop::bind(move || slice(props.details.get())))
                        .variant(Prop::bind(move || match props.variant.get() { ProductSpecsTableVariant::Rows => DescriptionListVariant::Rows, ProductSpecsTableVariant::Cells => DescriptionListVariant::Cells }))
                )
        })
    })
}
