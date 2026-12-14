//! 0885 StudyWorklist: a radiologist's worklist: studies by time, patient, modality, study and status, narrowed by modality chips, with how many are still unread. (compose 3d84b62d)

use ely_nsh_base::{BadgeVariant, DataTableVariant, Size, StackVariant, badge, chip_select, data_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StudyWorklist`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StudyWorklistProps {
    /// Each study: time, patient, modality, study, status.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The modality chips.
    #[prop(default)]
    pub modalities: Prop<Vec<SharedString>>,
    /// Studies not yet read.
    #[prop(default)]
    pub unread: Prop<u32>,
    /// Outline or ledger rows.
    #[prop(default)]
    pub variant: Prop<StudyWorklistVariant>,
}

/// The looks of [`StudyWorklist`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StudyWorklistVariant {
    /// Outlined rows.
    #[default]
    Outline,
    /// Ledger rows.
    Ledger,
}

/// What a [`StudyWorklist`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StudyWorklistEvent {
    /// A study was opened, by index in the full list.
    #[args(study)]
    Open(u32),
}

/// a radiologist's worklist: studies by time, patient, modality, study and status, narrowed by modality chips, with how many are still unread.
#[component]
pub fn StudyWorklist(props: StudyWorklistProps, cx: Scope<StudyWorklistEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let chips = signal(Vec::<String>::new());
            let keep = move || props.rows.with(|r| (0..r.len()).filter(|i| chips.with(|c| c.is_empty() || r[*i].get(2).map(|m| c.iter().any(|x| x == m.as_ref())).unwrap_or(false))).collect::<Vec<_>>());
            let left = move || SharedString::from(copy::SW_UNREAD().replace("{n}", &props.unread.get().to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    badge().label(Prop::bind(left)).announce(Prop::bind(left)).variant(BadgeVariant::Live)
                )
                .child(
                    chip_select().label(copy::SW_MODALITY()).items(props.modalities).value(Prop::bind(move || chips.with(|c| c.iter().map(|x| SharedString::from(x.clone())).collect::<Vec<_>>()))).on_change(move |v: &Vec<String>| chips.set(v.clone())).size(Size::Small)
                )
                .child(
                    data_table().label(copy::SW_LABEL()).columns(split(copy::SW_COLUMNS())).empty(copy::SW_EMPTY())
                        .rows(Prop::bind(move || { let k = keep(); props.rows.with(|r| k.iter().map(|i| r[*i].clone()).collect::<Vec<_>>()) }))
                        .variant(Prop::bind(move || match props.variant.get() { StudyWorklistVariant::Outline => DataTableVariant::Outline, StudyWorklistVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(StudyWorklistEvent::Open(*at as u32)) } })
                )
        })
    })
}
