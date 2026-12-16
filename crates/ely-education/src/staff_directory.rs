//! 1018 StaffDirectory: finding a member of staff: a search, a filter by department, the staff with role and room, and the one chosen on a card with keys to message or call. (compose 06b0671c)

use ely_nsh_base::{Size, StackVariant, UserCardVariant, list, search_field, segmented_control, stack, user_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StaffDirectory`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StaffDirectoryProps {
    /// The staff.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each one's role and room.
    #[prop(default)]
    pub roles: Prop<Vec<SharedString>>,
    /// Each one's department.
    #[prop(default)]
    pub departments: Prop<Vec<SharedString>>,
    /// Card or hover card.
    #[prop(default)]
    pub variant: Prop<StaffDirectoryVariant>,
}

/// The looks of [`StaffDirectory`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StaffDirectoryVariant {
    /// A card.
    #[default]
    Card,
    /// A hover card.
    Hover,
}

/// What a [`StaffDirectory`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StaffDirectoryEvent {
    /// Messaging was asked for.
    #[args(person)]
    Message(u32),
    /// Calling was asked for.
    #[args(person)]
    Call(u32),
}

/// finding a member of staff: a search, a filter by department, the staff with role and room, and the one chosen on a card with keys to message or call.
#[component]
pub fn StaffDirectory(props: StaffDirectoryProps, cx: Scope<StaffDirectoryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let query = signal(String::new());
            let dept = signal(0u32);
            let at = signal(None::<usize>);
            let depts = move || { let mut d = vec![SharedString::from(copy::SD_ALL())]; for x in props.departments.get() { if !d.contains(&x) { d.push(x) } } d };
            let keep = move || props.names.with(|n| props.departments.with(|d| { let q = query.with(|q| q.trim().to_lowercase()); let want = depts().get(dept.get() as usize).cloned();
                (0..n.len()).filter(|i| (q.is_empty() || n[*i].to_lowercase().contains(&q)) && (dept.get() == 0 || d.get(*i) == want.as_ref())).collect::<Vec<_>>() }));
            let shown = move || { let k = keep(); at.get().filter(|i| k.contains(i)).or_else(|| k.first().copied()) };
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::SD_SEARCH()).placeholder(copy::SD_PLACEHOLDER()).clear(copy::SD_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone())).on_clear(move || query.set(String::new()))
                )
                .child(
                    segmented_control().label(copy::SD_DEPARTMENT()).items(Prop::bind(depts)).value(Prop::bind(move || dept.get())).size(Size::Small).on_change(move |i: &u32| dept.set(*i))
                )
                .child(
                    list().label(copy::SD_LABEL()).empty(copy::SD_EMPTY())
                        .items(Prop::bind(move || { let k = keep(); props.names.with(|n| k.iter().map(|i| n[*i].clone()).collect::<Vec<_>>()) }))
                        .descriptions(Prop::bind(move || { let k = keep(); props.roles.with(|r| k.iter().filter_map(|i| r.get(*i).cloned()).collect::<Vec<_>>()) }))
                        .on_select(move |i: &u32| at.set(keep().get(*i as usize).copied()))
                )
                .child(
                    user_card().name(Prop::bind(move || shown().and_then(|i| props.names.with(|n| n.get(i).cloned())).unwrap_or_default())).bio(Prop::bind(move || shown().and_then(|i| props.roles.with(|r| r.get(i).cloned())).unwrap_or_default())).labels(split(copy::SD_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { StaffDirectoryVariant::Card => UserCardVariant::Card, StaffDirectoryVariant::Hover => UserCardVariant::Hover }))
                        .on_message(move || { if let Some(i) = shown() { cx.emit(StaffDirectoryEvent::Message(i as u32)) } })
                        .on_call(move || { if let Some(i) = shown() { cx.emit(StaffDirectoryEvent::Call(i as u32)) } })
                )
        })
    })
}
