//! 0802 FreightInvoiceTable: carrier invoices a page at a time: invoice, carrier, amount, due and status, the total of the page shown, a row opening the invoice. (compose ad5a89da)

use ely_nsh_base::{DataTableVariant, PaginationVariant, Size, StackVariant, data_table, number_display, pagination, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FreightInvoiceTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FreightInvoiceTableProps {
    /// Each invoice: number, carrier, amount, due, status.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each invoice's amount.
    #[prop(default)]
    pub amounts: Prop<Vec<f64>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Outlined or striped table.
    #[prop(default)]
    pub variant: Prop<FreightInvoiceTableVariant>,
}

/// The looks of [`FreightInvoiceTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FreightInvoiceTableVariant {
    /// An outlined table.
    #[default]
    Outline,
    /// A striped table.
    Striped,
}

/// What a [`FreightInvoiceTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FreightInvoiceTableEvent {
    /// An invoice was opened.
    #[args(invoice)]
    Open(u32),
}

/// carrier invoices a page at a time: invoice, carrier, amount, due and status, the total of the page shown, a row opening the invoice.
#[component]
pub fn FreightInvoiceTable(props: FreightInvoiceTableProps, cx: Scope<FreightInvoiceTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let page = signal(1u32);
            let per = 8usize;
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let range = move || { let n = props.rows.with(|r| r.len()); let a = ((page.get() as usize).max(1) - 1) * per; a.min(n)..(a + per).min(n) };
            stack().variant(StackVariant::Column)
                .child(
                    data_table().label(copy::FI_LABEL()).columns(split(copy::FI_COLUMNS())).empty(copy::FI_EMPTY()).size(Size::Small)
                        .rows(Prop::bind(move || props.rows.with(|r| r[range()].to_vec())))
                        .variant(Prop::bind(move || match props.variant.get() { FreightInvoiceTableVariant::Outline => DataTableVariant::Outline, FreightInvoiceTableVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| cx.emit(FreightInvoiceTableEvent::Open(range().start as u32 + *i)))
                )
                .child(
                    number_display().label(copy::FI_TOTAL()).value(Prop::bind(move || props.amounts.with(|a| a.iter().skip(range().start).take(range().len()).sum::<f64>()))).decimals(2).unit(props.currency)
                )
                .child(
                    pagination().page(Prop::bind(move || page.get())).total(Prop::bind(move || (props.rows.with(|r| r.len()).max(1) as u32).div_ceil(per as u32)))
                        .label(copy::FI_PAGES()).previous(copy::FI_PREVIOUS()).next(copy::FI_NEXT()).page_label(copy::FI_PAGE()).ellipsis(copy::FI_ELLIPSIS()).variant(PaginationVariant::Compact)
                        .on_change(move |p: &u32| page.set(*p))
                )
        })
    })
}
