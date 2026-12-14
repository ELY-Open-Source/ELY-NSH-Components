//! 0367 TimeAndSales: prints as they cross, newest on top, buyer or seller initiated; a chip keeps only block-size prints. (compose b5d59089)

use ely_nsh_base::{DataTableVariant, Size, StackVariant, data_table, stack, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TimeAndSales`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TimeAndSalesProps {
    /// Time, price, size and side per print, newest first.
    #[prop(default)]
    pub prints: Prop<Vec<Vec<SharedString>>>,
    /// The size from which a print counts as a block.
    #[prop(default)]
    pub block: Prop<f64>,
    /// Striped or ledger rows.
    #[prop(default)]
    pub variant: Prop<TimeAndSalesVariant>,
    /// The row height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`TimeAndSales`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TimeAndSalesVariant {
    /// Striped rows.
    #[default]
    Striped,
    /// Ruled ledger rows.
    Ledger,
}

/// prints as they cross, newest on top, buyer or seller initiated; a chip keeps only block-size prints.
#[component]
pub fn TimeAndSales(props: TimeAndSalesProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let blocks_only = signal(false);
            let columns: Vec<SharedString> = [copy::TS_TIME(), copy::TS_PRICE(), copy::TS_SIZE(), copy::TS_SIDE()].map(SharedString::from).to_vec();
            let rows = move || props.prints.with(|p| p.iter().filter(|r| !blocks_only.get() || r.get(2).and_then(|s| s.replace(',', "").parse::<f64>().ok()).unwrap_or_default() >= props.block.get()).cloned().collect::<Vec<_>>());
            stack().variant(StackVariant::Column).size(props.size)
                .child(
                    toggle_chip().label(copy::TS_BLOCKS()).pressed(Prop::bind(move || blocks_only.get())).size(props.size).on_change(move |on: &bool| blocks_only.set(*on))
                )
                .child(
                    data_table().label(copy::TS_TITLE()).columns(columns).rows(Prop::bind(rows)).empty(copy::TS_EMPTY()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { TimeAndSalesVariant::Striped => DataTableVariant::Striped, TimeAndSalesVariant::Ledger => DataTableVariant::Ledger }))
                )
        })
    })
}
