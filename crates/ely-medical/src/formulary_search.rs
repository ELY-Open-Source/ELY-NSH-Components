//! 0905 FormularySearch: looking up the formulary: a medicine found by name and narrowed by tier, each row with tier, prior authorisation and quantity limit, and the picked one's terms set out below. (compose 7c58d73b)

use ely_nsh_base::{DataTableVariant, DescriptionListVariant, Size, StackVariant, data_table, description_list, search_field, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FormularySearch`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FormularySearchProps {
    /// Each medicine: name, tier, prior authorisation, quantity limit.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Outline or striped rows.
    #[prop(default)]
    pub variant: Prop<FormularySearchVariant>,
}

/// The looks of [`FormularySearch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FormularySearchVariant {
    /// Outlined rows.
    #[default]
    Outline,
    /// Striped rows.
    Striped,
}

/// What a [`FormularySearch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FormularySearchEvent {
    /// A medicine was opened, by index in the full list.
    #[args(medicine)]
    Open(u32),
}

/// looking up the formulary: a medicine found by name and narrowed by tier, each row with tier, prior authorisation and quantity limit, and the picked one's terms set out below.
#[component]
pub fn FormularySearch(props: FormularySearchProps, cx: Scope<FormularySearchEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let query = signal(String::new());
            let tier = signal(0u32);
            let at = signal(None::<usize>);
            let keep = move || props.rows.with(|r| (0..r.len()).filter(|i| { let q = query.with(|q| q.trim().to_lowercase()); let t = tier.get(); (q.is_empty() || r[*i][0].to_lowercase().contains(&q)) && (t == 0 || r[*i].get(1).map(|x| x.as_ref() == t.to_string()).unwrap_or(false)) }).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::FS_SEARCH()).placeholder(copy::FS_PLACEHOLDER()).clear(copy::FS_CLEAR()).on_change(move |v: &String| query.set(v.clone())).on_clear(move || query.set(String::new()))
                )
                .child(
                    segmented_control().label(copy::FS_TIER()).items(split(copy::FS_TIERS())).value(Prop::bind(move || tier.get())).on_change(move |i: &u32| tier.set(*i)).size(Size::Small)
                )
                .child(
                    data_table().label(copy::FS_LABEL()).columns(split(copy::FS_COLUMNS())).empty(copy::FS_EMPTY())
                        .rows(Prop::bind(move || { let k = keep(); props.rows.with(|r| k.iter().map(|i| r[*i].clone()).collect::<Vec<_>>()) }))
                        .variant(Prop::bind(move || match props.variant.get() { FormularySearchVariant::Outline => DataTableVariant::Outline, FormularySearchVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| { if let Some(x) = keep().get(*i as usize) { at.set(Some(*x)); cx.emit(FormularySearchEvent::Open(*x as u32)) } })
                )
                .child(
                    description_list().title(copy::FS_TERMS_TITLE()).terms(split(copy::FS_TERMS())).variant(DescriptionListVariant::Cells)
                        .details(Prop::bind(move || at.get().map(|i| props.rows.with(|r| r.get(i).map(|x| x[1.min(x.len())..].to_vec()).unwrap_or_default())).unwrap_or_default()))
                )
        })
    })
}
