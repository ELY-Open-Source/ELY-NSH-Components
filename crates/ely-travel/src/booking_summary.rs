//! 1801 BookingSummary: the whole booking before paying: each item with its parts folded under it and their prices, the total, and a pay key that spins while it pays. (compose cd2e5442)

use ely_nsh_base::{KpiStripVariant, LoadingButtonVariant, PanelVariant, Size, TreeTableVariant, kpi_strip, loading_button, panel, tree_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BookingSummary`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BookingSummaryProps {
    /// Each row: item and price.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each row's depth: 0 an item, 1 a part of it.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// The total, as shown.
    #[prop(default)]
    pub total: Prop<SharedString>,
    /// Payment is under way.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// A table or an outline.
    #[prop(default)]
    pub variant: Prop<BookingSummaryVariant>,
}

/// The looks of [`BookingSummary`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BookingSummaryVariant {
    /// A table.
    #[default]
    Table,
    /// An outline.
    Outline,
}

/// What a [`BookingSummary`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BookingSummaryEvent {
    /// Pay was pressed.
    Pay,
}

/// the whole booking before paying: each item with its parts folded under it and their prices, the total, and a pay key that spins while it pays.
#[component]
pub fn BookingSummary(props: BookingSummaryProps, cx: Scope<BookingSummaryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::BS_TITLE()).meta(props.total).variant(PanelVariant::Ruled)
                .child(
                    tree_table().label(copy::BS_ITEMS()).columns(split(copy::BS_COLUMNS())).rows(props.rows).depths(props.depths)
                        .variant(Prop::bind(move || match props.variant.get() { BookingSummaryVariant::Table => TreeTableVariant::Table, BookingSummaryVariant::Outline => TreeTableVariant::Outline }))
                )
                .child(
                    kpi_strip().label(copy::BS_TOTALS()).items(split(copy::BS_TOTAL_ITEMS())).values(Prop::bind(move || vec![props.total.get()])).variant(KpiStripVariant::Ink)
                )
                .child(
                    loading_button().label(copy::BS_PAY()).loading(props.loading).variant(LoadingButtonVariant::Primary).size(Size::Large).on_press(move || cx.emit(BookingSummaryEvent::Pay))
                )
        })
    })
}
