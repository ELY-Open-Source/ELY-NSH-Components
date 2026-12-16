//! 0544 ReconciliationTable: the books against the bank: rows filtered by matched, unmatched or partial, the difference left in a window, matching run with a key. (compose e926d1c2)

use ely_nsh_base::{ButtonVariant, ChipSelectVariant, DataTableVariant, MonoReadoutVariant, Size, StackVariant, button, chip_select, data_table, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReconciliationTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReconciliationTableProps {
    /// Date, reference, ledger amount, bank amount and status per row.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The amount left unmatched, as the caller writes it.
    #[prop(default)]
    pub difference: Prop<SharedString>,
    /// Ledger or outlined rows.
    #[prop(default)]
    pub variant: Prop<ReconciliationTableVariant>,
}

/// The looks of [`ReconciliationTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReconciliationTableVariant {
    /// Ruled ledger rows.
    #[default]
    Ledger,
    /// Outlined rows.
    Outline,
}

/// What a [`ReconciliationTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReconciliationTableEvent {
    /// Matching was asked for.
    Match,
    /// A row was opened, by its index among all rows.
    #[args(index)]
    Select(u32),
}

/// the books against the bank: rows filtered by matched, unmatched or partial, the difference left in a window, matching run with a key.
#[component]
pub fn ReconciliationTable(props: ReconciliationTableProps, cx: Scope<ReconciliationTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let shown = signal(Vec::<String>::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let kept = move || props.rows.with(|r| r.iter().enumerate().filter(|(_, row)| shown.with(|s| s.is_empty() || row.get(4).is_some_and(|st| s.iter().any(|x| x.as_str() == st.as_str())))).map(|(i, _)| i).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    chip_select().label(copy::RT_FILTER()).items(split(copy::RT_STATUSES())).variant(ChipSelectVariant::Outline).size(Size::Small)
                        .value(Prop::bind(move || shown.with(|s| s.iter().map(|x| SharedString::from(x.clone())).collect::<Vec<_>>())))
                        .on_change(move |v: &Vec<String>| shown.set(v.clone()))
                )
                .child(
                    data_table().label(copy::RT_TITLE()).columns(split(copy::RT_COLUMNS())).empty(copy::RT_EMPTY()).size(Size::Small)
                        .rows(Prop::bind(move || props.rows.with(|r| kept().into_iter().map(|i| r[i].clone()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { ReconciliationTableVariant::Ledger => DataTableVariant::Ledger, ReconciliationTableVariant::Outline => DataTableVariant::Outline }))
                        .on_select(move |i: &u32| cx.emit(ReconciliationTableEvent::Select(kept().get(*i as usize).copied().unwrap_or_default() as u32)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::RT_DIFFERENCE()).value(props.difference).places(12).variant(MonoReadoutVariant::Frame).size(Size::Small)
                        )
                        .child(
                            button().label(copy::RT_MATCH()).variant(ButtonVariant::Outline).on_press(move || cx.emit(ReconciliationTableEvent::Match))
                        )
                )
        })
    })
}
