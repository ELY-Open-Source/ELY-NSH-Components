//! 0754 MultiWarehouseStock: one SKU list across every warehouse as a cross table with totals; a cell picked names its SKU and warehouse below. (compose ad5a89da)

use ely_nsh_base::{PivotTableVariant, StackVariant, TextVariant, pivot_table, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MultiWarehouseStock`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MultiWarehouseStockProps {
    /// The SKUs, down the side.
    #[prop(default)]
    pub skus: Prop<Vec<SharedString>>,
    /// The warehouses, across the top.
    #[prop(default)]
    pub warehouses: Prop<Vec<SharedString>>,
    /// Units per SKU per warehouse.
    #[prop(default)]
    pub units: Prop<Vec<Vec<f64>>>,
    /// Heat or plain cells.
    #[prop(default)]
    pub variant: Prop<MultiWarehouseStockVariant>,
}

/// The looks of [`MultiWarehouseStock`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MultiWarehouseStockVariant {
    /// Heat cells.
    #[default]
    Heat,
    /// Plain cells.
    Plain,
}

/// What a [`MultiWarehouseStock`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MultiWarehouseStockEvent {
    /// A cell was picked, SKU by SKU.
    #[args(cell)]
    Select(u32),
}

/// one SKU list across every warehouse as a cross table with totals; a cell picked names its SKU and warehouse below.
#[component]
pub fn MultiWarehouseStock(props: MultiWarehouseStockProps, cx: Scope<MultiWarehouseStockEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(None::<u32>);
            let named = dynamic(move || match picked.get() {
                Some(i) => { let per = props.warehouses.with(|w| w.len()).max(1); let (r, c) = (i as usize / per, i as usize % per);
                    text().text(SharedString::from(copy::MW_CELL().replace("{sku}", &props.skus.with(|s| s.get(r).cloned().unwrap_or_default())).replace("{warehouse}", &props.warehouses.with(|w| w.get(c).cloned().unwrap_or_default()))))
                        .variant(TextVariant::Card).into_element() }
                None => text().text(copy::MW_HINT()).variant(TextVariant::Muted).into_element(),
            });
            stack().variant(StackVariant::Column)
                .child(
                    pivot_table().label(copy::MW_LABEL()).row_field(copy::MW_SKU()).column_field(copy::MW_WAREHOUSE()).rows(props.skus).columns(props.warehouses).values(props.units).total(copy::MW_TOTAL())
                        .variant(Prop::bind(move || match props.variant.get() { MultiWarehouseStockVariant::Heat => PivotTableVariant::Heat, MultiWarehouseStockVariant::Plain => PivotTableVariant::Plain }))
                        .on_select(move |i: &u32| { picked.set(Some(*i)); cx.emit(MultiWarehouseStockEvent::Select(*i)) })
                )
                .child(
                    named
                )
        })
    })
}
