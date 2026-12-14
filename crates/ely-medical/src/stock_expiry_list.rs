//! 0906 StockExpiryList: pharmacy stock running out of date: how many packs expire in each coming month as bars, the lots inside the window picked, and each lot with medicine, lot, date and quantity. (compose 3d84b62d)

use ely_nsh_base::{BarChartVariant, DataTableVariant, Size, StackVariant, bar_chart, data_table, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StockExpiryList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StockExpiryListProps {
    /// The coming months.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// Packs expiring each month.
    #[prop(default)]
    pub counts: Prop<Vec<f64>>,
    /// Each lot: medicine, lot, expiry, quantity, days left.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Ledger or striped rows.
    #[prop(default)]
    pub variant: Prop<StockExpiryListVariant>,
}

/// The looks of [`StockExpiryList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StockExpiryListVariant {
    /// Ledger rows.
    #[default]
    Ledger,
    /// Striped rows.
    Striped,
}

/// pharmacy stock running out of date: how many packs expire in each coming month as bars, the lots inside the window picked, and each lot with medicine, lot, date and quantity.
#[component]
pub fn StockExpiryList(props: StockExpiryListProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let window = signal(0u32);
            let limit = move || [30, 60, 90][window.get().min(2) as usize];
            stack().variant(StackVariant::Column)
                .child(
                    bar_chart().label(copy::SE_CHART()).series(split(copy::SE_SERIES())).categories(props.months).values(Prop::bind(move || vec![props.counts.get()])).unit(copy::SE_PACKS()).variant(BarChartVariant::Grouped)
                )
                .child(
                    segmented_control().label(copy::SE_WINDOW()).items(split(copy::SE_WINDOWS())).value(Prop::bind(move || window.get())).on_change(move |i: &u32| window.set(*i)).size(Size::Small)
                )
                .child(
                    data_table().label(copy::SE_LABEL()).columns(split(copy::SE_COLUMNS())).empty(copy::SE_EMPTY())
                        .rows(Prop::bind(move || props.rows.with(|r| r.iter().filter(|x| x.get(4).and_then(|d| d.parse::<u32>().ok()).map(|d| d <= limit()).unwrap_or(false)).map(|x| x[..4.min(x.len())].to_vec()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { StockExpiryListVariant::Ledger => DataTableVariant::Ledger, StockExpiryListVariant::Striped => DataTableVariant::Striped }))
                )
        })
    })
}
