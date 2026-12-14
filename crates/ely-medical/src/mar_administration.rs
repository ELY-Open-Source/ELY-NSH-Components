//! 0902 MarAdministration: the medication administration record for a shift: each scheduled dose with time, medicine, dose, route and status, a row picked and marked given, held or refused, and the counts of each. (compose 3d84b62d)

use ely_nsh_base::{DataTableVariant, StackVariant, button_group, data_table, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MarAdministration`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MarAdministrationProps {
    /// Each dose: time, medicine, dose, route.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Ledger or striped rows.
    #[prop(default)]
    pub variant: Prop<MarAdministrationVariant>,
}

/// The looks of [`MarAdministration`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MarAdministrationVariant {
    /// Ledger rows.
    #[default]
    Ledger,
    /// Striped rows.
    Striped,
}

/// What a [`MarAdministration`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MarAdministrationEvent {
    /// A dose was marked: 0 given, 1 held, 2 refused.
    #[args(dose, status)]
    Record(u32, u32),
}

/// the medication administration record for a shift: each scheduled dose with time, medicine, dose, route and status, a row picked and marked given, held or refused, and the counts of each.
#[component]
pub fn MarAdministration(props: MarAdministrationProps, cx: Scope<MarAdministrationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let marks = signal(Vec::<Option<u32>>::new());
            effect(move || marks.set(vec![None; props.rows.with(|r| r.len())]));
            let at = signal(None::<u32>);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::MA_COUNTS()).items(split(copy::MA_STATUSES())).values(Prop::bind(move || (0..3).map(|k| SharedString::from(marks.with(|m| m.iter().filter(|x| **x == Some(k)).count()).to_string())).collect::<Vec<_>>()))
                )
                .child(
                    data_table().label(copy::MA_LABEL()).columns(split(copy::MA_COLUMNS())).empty(copy::MA_EMPTY())
                        .rows(Prop::bind(move || { let words = split(copy::MA_STATUSES()); props.rows.with(|r| marks.with(|m| r.iter().enumerate().map(|(i, row)| { let mut x = row.clone(); x.push(m.get(i).copied().flatten().map(|k| words[k as usize].clone()).unwrap_or_else(|| SharedString::from(copy::MA_DUE()))); x }).collect::<Vec<_>>())) }))
                        .variant(Prop::bind(move || match props.variant.get() { MarAdministrationVariant::Ledger => DataTableVariant::Ledger, MarAdministrationVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| at.set(Some(*i)))
                )
                .child(
                    button_group().label(copy::MA_MARK()).items(split(copy::MA_STATUSES())).disabled(Prop::bind(move || at.get().is_none()))
                        .on_press(move |k: &u32| { if let Some(i) = at.get() { marks.update(|m| if let Some(x) = m.get_mut(i as usize) { *x = Some(*k) }); cx.emit(MarAdministrationEvent::Record(i, *k)) } })
                )
        })
    })
}
