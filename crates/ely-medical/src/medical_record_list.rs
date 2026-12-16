//! 0820 MedicalRecordList: a patient's records, newest first: a search that narrows the rows as it is typed, the count found, and each row opening its record. (compose 7c58d73b)

use ely_nsh_base::{BadgeVariant, DataTableVariant, StackVariant, badge, data_table, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MedicalRecordList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MedicalRecordListProps {
    /// Each record: date, kind, clinician, title.
    #[prop(default)]
    pub records: Prop<Vec<Vec<SharedString>>>,
    /// Outline or striped rows.
    #[prop(default)]
    pub variant: Prop<MedicalRecordListVariant>,
}

/// The looks of [`MedicalRecordList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MedicalRecordListVariant {
    /// Outlined rows.
    #[default]
    Outline,
    /// Striped rows.
    Striped,
}

/// What a [`MedicalRecordList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MedicalRecordListEvent {
    /// A record was opened, by its index in the full list.
    #[args(record)]
    Open(u32),
}

/// a patient's records, newest first: a search that narrows the rows as it is typed, the count found, and each row opening its record.
#[component]
pub fn MedicalRecordList(props: MedicalRecordListProps, cx: Scope<MedicalRecordListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let query = signal(String::new());
            let found = move || props.records.with(|r| r.iter().enumerate().filter(|(_, row)| { let q = query.with(|q| q.trim().to_lowercase()); q.is_empty() || row.iter().any(|c| c.to_lowercase().contains(&q)) }).map(|(i, _)| i).collect::<Vec<_>>());
            let count = move || SharedString::from(copy::MR_FOUND().replace("{n}", &found().len().to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::MR_SEARCH()).placeholder(copy::MR_PLACEHOLDER()).clear(copy::MR_CLEAR()).on_change(move |v: &String| query.set(v.clone())).on_clear(move || query.set(String::new()))
                )
                .child(
                    badge().label(Prop::bind(count)).announce(Prop::bind(count)).variant(BadgeVariant::Outline)
                )
                .child(
                    data_table().label(copy::MR_LABEL()).columns(split(copy::MR_COLUMNS())).empty(copy::MR_EMPTY())
                        .rows(Prop::bind(move || { let keep = found(); props.records.with(|r| keep.iter().map(|i| r[*i].clone()).collect::<Vec<_>>()) }))
                        .variant(Prop::bind(move || match props.variant.get() { MedicalRecordListVariant::Outline => DataTableVariant::Outline, MedicalRecordListVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| { if let Some(at) = found().get(*i as usize) { cx.emit(MedicalRecordListEvent::Open(*at as u32)) } })
                )
        })
    })
}
