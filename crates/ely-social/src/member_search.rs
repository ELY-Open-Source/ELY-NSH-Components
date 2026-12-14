//! 1917 MemberSearch: finding a member: a search line, role chips to narrow it, the count found, and the matches with their roles. (compose 514165b9)

use ely_nsh_base::{CaptionVariant, ChipSelectVariant, ListVariant, SearchFieldVariant, Size, StackVariant, caption, chip_select, list, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MemberSearch`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MemberSearchProps {
    /// The members.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each member's role.
    #[prop(default)]
    pub roles: Prop<Vec<SharedString>>,
    /// Plain or ranked rows.
    #[prop(default)]
    pub variant: Prop<MemberSearchVariant>,
}

/// The looks of [`MemberSearch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MemberSearchVariant {
    /// Plain rows.
    #[default]
    Rows,
    /// Ranked rows.
    Index,
}

/// What a [`MemberSearch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MemberSearchEvent {
    /// A member was opened.
    #[args(member)]
    Select(u32),
}

/// finding a member: a search line, role chips to narrow it, the count found, and the matches with their roles.
#[component]
pub fn MemberSearch(props: MemberSearchProps, cx: Scope<MemberSearchEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(SharedString::default());
            let picked = signal(Vec::<String>::new());
            let found = move || { let q = query.get().to_lowercase(); props.names.with(|n| n.iter().enumerate().filter(|(i, m)| m.to_lowercase().contains(&q) && picked.with(|p| p.is_empty() || props.roles.with(|r| r.get(*i).is_some_and(|r| p.contains(&r.to_string()))))).map(|(i, _)| i).collect::<Vec<_>>()) };
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::MS_SEARCH()).placeholder(copy::MS_FIND()).clear(copy::MS_CLEAR()).variant(SearchFieldVariant::Outline)
                        .on_change(move |v: &String| query.set(v.clone().into()))
                )
                .child(
                    chip_select().label(copy::MS_ROLES()).value(Prop::bind(move || picked.get().into_iter().map(SharedString::from).collect::<Vec<_>>())).variant(ChipSelectVariant::Accent).size(Size::Small)
                        .items(Prop::bind(move || props.roles.with(|r| { let mut u: Vec<SharedString> = Vec::new(); for x in r { if !u.contains(x) { u.push(x.clone()) } } u })))
                        .on_change(move |v: &Vec<String>| picked.set(v.clone()))
                )
                .child(
                    caption().text(Prop::bind(move || SharedString::from(copy::MS_FOUND().replace("{n}", &found().len().to_string())))).variant(CaptionVariant::Note)
                )
                .child(
                    list().label(copy::MS_LABEL()).empty(copy::MS_NONE())
                        .items(Prop::bind(move || found().into_iter().map(|i| props.names.with(|n| n[i].clone())).collect::<Vec<_>>()))
                        .descriptions(Prop::bind(move || found().into_iter().map(|i| props.roles.with(|r| r.get(i).cloned().unwrap_or_default())).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { MemberSearchVariant::Rows => ListVariant::Rows, MemberSearchVariant::Index => ListVariant::Index }))
                        .on_select(move |k: &u32| if let Some(i) = found().get(*k as usize) { cx.emit(MemberSearchEvent::Select(*i as u32)) })
                )
        })
    })
}
