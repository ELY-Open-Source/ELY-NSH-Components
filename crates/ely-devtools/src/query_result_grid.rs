//! 1225 QueryResultGrid: the rows a query returned: how many and how fast, a key to copy them as CSV, the rows a page at a time, and the pages. (compose 82517136)

use ely_nsh_base::{CopyButtonVariant, DataTableVariant, PaginationVariant, Size, StackVariant, TextVariant, copy_button, data_table, pagination, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QueryResultGrid`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QueryResultGridProps {
    /// The column names.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// The rows.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// How long the query took.
    #[prop(default)]
    pub millis: Prop<f64>,
    /// Outline, striped or ledger.
    #[prop(default)]
    pub variant: Prop<QueryResultGridVariant>,
}

/// The looks of [`QueryResultGrid`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QueryResultGridVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// the rows a query returned: how many and how fast, a key to copy them as CSV, the rows a page at a time, and the pages.
#[component]
pub fn QueryResultGrid(props: QueryResultGridProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let page = signal(1u32);
            let per = 50usize;
            let pages = move || props.rows.with(|r| r.len().div_ceil(per).max(1)) as u32;
            let csv = move || props.columns.with(|c| props.rows.with(|r| std::iter::once(c.join(",")).chain(r.iter().map(|x| x.join(","))).collect::<Vec<_>>().join("\n")));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::QR_SUMMARY().replace("{n}", &props.rows.with(|r| r.len()).to_string()).replace("{ms}", &format!("{:.0}", props.millis.get())))))
                        )
                        .child(
                            copy_button().label(copy::QR_COPY()).value(Prop::bind(move || SharedString::from(csv()))).variant(CopyButtonVariant::Outline).size(Size::Small)
                        )
                )
                .child(
                    data_table().label(copy::QR_LABEL()).columns(props.columns).empty(copy::QR_EMPTY()).sort(copy::QR_SORT()).size(Size::Small)
                        .rows(Prop::bind(move || props.rows.with(|r| r.iter().skip((page.get() as usize - 1) * per).take(per).cloned().collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { QueryResultGridVariant::Outline => DataTableVariant::Outline, QueryResultGridVariant::Striped => DataTableVariant::Striped, QueryResultGridVariant::Ledger => DataTableVariant::Ledger }))
                )
                .child(
                    pagination().page(Prop::bind(move || page.get())).total(Prop::bind(pages)).label(copy::QR_PAGES()).previous(copy::QR_PREVIOUS()).next(copy::QR_NEXT()).page_label(copy::QR_PAGE()).ellipsis(copy::QR_ELLIPSIS())
                        .variant(PaginationVariant::Compact).on_change(move |p: &u32| page.set(*p))
                )
        })
    })
}
