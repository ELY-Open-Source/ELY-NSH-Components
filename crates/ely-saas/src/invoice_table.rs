//! 1110 InvoiceTable: past and open invoices: the amount still owed on top, a status filter, and a table of number, date, amount and status; choosing a row downloads it. (compose 3f0af7ff)

use ely_nsh_base::{DataTableVariant, NumberDisplayVariant, Size, StackVariant, data_table, number_display, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InvoiceTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InvoiceTableProps {
    /// The invoice numbers.
    #[prop(default)]
    pub numbers: Prop<Vec<SharedString>>,
    /// Each invoice's date.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// Each invoice's amount.
    #[prop(default)]
    pub amounts: Prop<Vec<f64>>,
    /// Each invoice's status: 0 paid, 1 open, 2 overdue.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Outlined, striped or ledger table.
    #[prop(default)]
    pub variant: Prop<InvoiceTableVariant>,
}

/// The looks of [`InvoiceTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InvoiceTableVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`InvoiceTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InvoiceTableEvent {
    /// An invoice was asked for.
    #[args(invoice)]
    Download(u32),
}

/// past and open invoices: the amount still owed on top, a status filter, and a table of number, date, amount and status; choosing a row downloads it.
#[component]
pub fn InvoiceTable(props: InvoiceTableProps, cx: Scope<InvoiceTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let status = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let keep = move || props.statuses.with(|s| s.iter().enumerate().filter(|(_, x)| status.get() == 0 || **x + 1 == status.get()).map(|(i, _)| i).collect::<Vec<_>>());
            let owed = move || props.amounts.with(|a| props.statuses.with(|s| a.iter().zip(s.iter()).filter(|(_, x)| **x > 0).map(|(v, _)| *v).sum::<f64>()));
            let rows = move || keep().into_iter().map(|i| vec![props.numbers.with(|n| n.get(i).cloned().unwrap_or_default()), props.dates.with(|d| d.get(i).cloned().unwrap_or_default()),
                SharedString::from(format!("{:.2} {}", props.amounts.with(|a| a.get(i).copied().unwrap_or(0.0)), props.currency.get())),
                SharedString::from(ely_nsh_base::copy::parts(copy::IT_STATUSES()).into_iter().nth(props.statuses.with(|s| s.get(i).copied().unwrap_or(0)) as usize + 1).unwrap_or_default())]).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    number_display().label(copy::IT_OWED()).value(Prop::bind(owed)).decimals(2).unit(props.currency).variant(NumberDisplayVariant::Plain)
                )
                .child(
                    segmented_control().label(copy::IT_FILTER()).items(split(copy::IT_STATUSES())).value(Prop::bind(move || status.get())).size(Size::Small).on_change(move |i: &u32| status.set(*i))
                )
                .child(
                    data_table().label(copy::IT_LABEL()).columns(split(copy::IT_COLUMNS())).rows(Prop::bind(rows)).empty(copy::IT_EMPTY()).sort(copy::IT_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { InvoiceTableVariant::Outline => DataTableVariant::Outline, InvoiceTableVariant::Striped => DataTableVariant::Striped, InvoiceTableVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(InvoiceTableEvent::Download(*at as u32)) } })
                )
        })
    })
}
