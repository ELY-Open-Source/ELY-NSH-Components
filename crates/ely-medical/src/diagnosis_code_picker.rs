//! 0861 DiagnosisCodePicker: coding a visit: codes found by code or words in a table, each picked code added as a tag that can be dropped, the first one marked primary. (compose 7c58d73b)

use ely_nsh_base::{DataTableVariant, Size, StackVariant, TagVariant, data_table, search_field, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DiagnosisCodePicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DiagnosisCodePickerProps {
    /// The codes: code, description.
    #[prop(default)]
    pub codes: Prop<Vec<Vec<SharedString>>>,
    /// Outline or ledger rows.
    #[prop(default)]
    pub variant: Prop<DiagnosisCodePickerVariant>,
}

/// The looks of [`DiagnosisCodePicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DiagnosisCodePickerVariant {
    /// Outlined rows.
    #[default]
    Outline,
    /// Ledger rows.
    Ledger,
}

/// What a [`DiagnosisCodePicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DiagnosisCodePickerEvent {
    /// The picked codes changed, primary first.
    #[args(codes)]
    Change(Vec<String>),
}

/// coding a visit: codes found by code or words in a table, each picked code added as a tag that can be dropped, the first one marked primary.
#[component]
pub fn DiagnosisCodePicker(props: DiagnosisCodePickerProps, cx: Scope<DiagnosisCodePickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let query = signal(String::new());
            let picked = signal(Vec::<String>::new());
            let keep = move || props.codes.with(|c| (0..c.len()).filter(|i| { let q = query.with(|q| q.trim().to_lowercase()); q.is_empty() || c[*i].iter().any(|x| x.to_lowercase().contains(&q)) }).collect::<Vec<_>>());
            let tags = dynamic(move || stack().variant(StackVariant::Row)
                .children(picked.get().into_iter().enumerate().map(|(i, c)| tag().label(if i == 0 { format!("{c} · {}", copy::DX_PRIMARY()) } else { c }).remove(copy::DX_REMOVE()).variant(if i == 0 { TagVariant::Ink } else { TagVariant::Outline })
                    .on_remove(move || { picked.update(|p| { p.remove(i); }); cx.emit(DiagnosisCodePickerEvent::Change(picked.get())) })))
                .into_element());
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::DX_SEARCH()).placeholder(copy::DX_PLACEHOLDER()).clear(copy::DX_CLEAR()).on_change(move |v: &String| query.set(v.clone())).on_clear(move || query.set(String::new()))
                )
                .child(
                    tags
                )
                .child(
                    data_table().label(copy::DX_LABEL()).columns(split(copy::DX_COLUMNS())).empty(copy::DX_EMPTY()).size(Size::Small)
                        .rows(Prop::bind(move || { let k = keep(); props.codes.with(|c| k.iter().map(|i| c[*i].clone()).collect::<Vec<_>>()) }))
                        .variant(Prop::bind(move || match props.variant.get() { DiagnosisCodePickerVariant::Outline => DataTableVariant::Outline, DiagnosisCodePickerVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| { if let Some(code) = keep().get(*i as usize).and_then(|at| props.codes.with(|c| c[*at].first().map(|x| x.to_string()))) { picked.update(|p| if !p.contains(&code) { p.push(code) }); cx.emit(DiagnosisCodePickerEvent::Change(picked.get())) } })
                )
        })
    })
}
