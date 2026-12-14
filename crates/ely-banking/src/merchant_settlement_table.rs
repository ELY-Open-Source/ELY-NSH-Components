//! 0539 MerchantSettlementTable: a merchant's settlements: gross, fees and net in a strip, rows filtered by status, paged. (compose 4b766c6f)

use ely_nsh_base::{DataTableVariant, KpiStripVariant, Size, StackVariant, data_table, kpi_strip, pagination, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MerchantSettlementTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MerchantSettlementTableProps {
    /// Gross, fees and net, as the caller writes them.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Date, batch, gross, fees, net and status per settlement.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// How many pages there are.
    #[prop(default)]
    pub pages: Prop<u32>,
    /// Ledger or striped rows.
    #[prop(default)]
    pub variant: Prop<MerchantSettlementTableVariant>,
}

/// The looks of [`MerchantSettlementTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MerchantSettlementTableVariant {
    /// Ruled ledger rows.
    #[default]
    Ledger,
    /// Striped rows.
    Striped,
}

/// What a [`MerchantSettlementTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MerchantSettlementTableEvent {
    /// A settlement was opened, by its index among all rows.
    #[args(index)]
    Select(u32),
    /// Another page was asked for, from 1.
    #[args(page)]
    Page(u32),
}

/// a merchant's settlements: gross, fees and net in a strip, rows filtered by status, paged.
#[component]
pub fn MerchantSettlementTable(props: MerchantSettlementTableProps, cx: Scope<MerchantSettlementTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let status = signal(0u32);
            let page = signal(1u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let kept = move || props.rows.with(|r| r.iter().enumerate().filter(|(_, row)| status.get() == 0 || row.get(5).cloned() == ely_nsh_base::copy::parts(copy::MS_STATUSES()).into_iter().nth(status.get() as usize)).map(|(i, _)| i).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::MS_FIGURES()).items(split(copy::MS_FIGURE_NAMES())).values(props.figures).variant(KpiStripVariant::Strip)
                )
                .child(
                    segmented_control().label(copy::MS_FILTER()).items(split(copy::MS_STATUSES())).value(Prop::bind(move || status.get())).size(Size::Small)
                        .on_change(move |i: &u32| status.set(*i))
                )
                .child(
                    data_table().label(copy::MS_TITLE()).columns(split(copy::MS_COLUMNS())).empty(copy::MS_EMPTY()).size(Size::Small)
                        .rows(Prop::bind(move || props.rows.with(|r| kept().into_iter().map(|i| r[i].clone()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { MerchantSettlementTableVariant::Ledger => DataTableVariant::Ledger, MerchantSettlementTableVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| cx.emit(MerchantSettlementTableEvent::Select(kept().get(*i as usize).copied().unwrap_or_default() as u32)))
                )
                .child(
                    pagination().page(Prop::bind(move || page.get())).total(props.pages).label(copy::MS_PAGES()).previous(copy::MS_PREVIOUS()).next(copy::MS_NEXT()).page_label(copy::MS_PAGE()).ellipsis(copy::MS_MORE())
                        .on_change(move |p: &u32| { page.set(*p); cx.emit(MerchantSettlementTableEvent::Page(*p)) })
                )
        })
    })
}
