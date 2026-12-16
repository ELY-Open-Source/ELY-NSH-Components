//! 0876 LabResultTable: a set of lab results: how many in all and how many high or low on a strip, a switch to show only those out of range, and test, value, unit, range and flag in rows. (compose 7c58d73b)

use ely_nsh_base::{DataTableVariant, KpiStripVariant, StackVariant, data_table, kpi_strip, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LabResultTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LabResultTableProps {
    /// Each result: test, value, unit, range, flag (empty when in range).
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Ledger or striped rows.
    #[prop(default)]
    pub variant: Prop<LabResultTableVariant>,
}

/// The looks of [`LabResultTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LabResultTableVariant {
    /// Ledger rows.
    #[default]
    Ledger,
    /// Striped rows.
    Striped,
}

/// What a [`LabResultTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LabResultTableEvent {
    /// A result was opened, by index in the full list.
    #[args(result)]
    Open(u32),
}

/// a set of lab results: how many in all and how many high or low on a strip, a switch to show only those out of range, and test, value, unit, range and flag in rows.
#[component]
pub fn LabResultTable(props: LabResultTableProps, cx: Scope<LabResultTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let only = signal(false);
            let flag = move |r: &Vec<SharedString>| r.get(4).cloned().unwrap_or_default();
            let keep = move || props.rows.with(|r| (0..r.len()).filter(|i| !only.get() || !flag(&r[*i]).is_empty()).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::LT_COUNTS()).items(split(copy::LT_COUNT_NAMES())).variant(KpiStripVariant::Ink)
                        .values(Prop::bind(move || props.rows.with(|r| vec![r.len(), r.iter().filter(|x| flag(x).starts_with('H')).count(), r.iter().filter(|x| flag(x).starts_with('L')).count()].into_iter().map(|n| SharedString::from(n.to_string())).collect::<Vec<_>>())))
                )
                .child(
                    switch().label(copy::LT_ONLY()).hint(copy::LT_ONLY_HINT()).on(copy::LT_ON()).off(copy::LT_OFF()).checked(Prop::bind(move || only.get())).on_change(move |b: &bool| only.set(*b))
                )
                .child(
                    data_table().label(copy::LT_LABEL()).columns(split(copy::LT_COLUMNS())).empty(copy::LT_EMPTY())
                        .rows(Prop::bind(move || { let k = keep(); props.rows.with(|r| k.iter().map(|i| r[*i].clone()).collect::<Vec<_>>()) }))
                        .variant(Prop::bind(move || match props.variant.get() { LabResultTableVariant::Ledger => DataTableVariant::Ledger, LabResultTableVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(LabResultTableEvent::Open(*at as u32)) } })
                )
        })
    })
}
