//! 2414 ServiceSearch: searching the services: a search bar with scopes and recent searches, and the matches with their department in a table to open. (compose 13cd6e1b)

use ely_nsh_base::{SearchBarEvent, SearchBarVariant, Size, StackVariant, data_table, search_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ServiceSearch`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ServiceSearchProps {
    /// The services.
    #[prop(default)]
    pub services: Prop<Vec<SharedString>>,
    /// Each service's department.
    #[prop(default)]
    pub departments: Prop<Vec<SharedString>>,
    /// Recent searches, newest first.
    #[prop(default)]
    pub recent: Prop<Vec<SharedString>>,
    /// Docked or inset.
    #[prop(default)]
    pub variant: Prop<ServiceSearchVariant>,
}

/// The looks of [`ServiceSearch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ServiceSearchVariant {
    /// Docked.
    #[default]
    Docked,
    /// Inset.
    Inset,
}

/// What a [`ServiceSearch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ServiceSearchEvent {
    /// A search was run.
    #[args(scope, query)]
    Search(u32, String),
    /// A match was opened.
    #[args(service)]
    Open(u32),
}

/// searching the services: a search bar with scopes and recent searches, and the matches with their department in a table to open.
#[component]
pub fn ServiceSearch(props: ServiceSearchProps, cx: Scope<ServiceSearchEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let query = signal(SharedString::default());
            let shown = move || { let q = query.get().to_lowercase(); props.services.with(|s| s.iter().enumerate().filter(|(_, n)| n.to_lowercase().contains(&q)).map(|(i, _)| i).collect::<Vec<_>>()) };
            let rows = move || shown().into_iter().map(|i| vec![props.services.with(|s| s.get(i).cloned().unwrap_or_default()), props.departments.with(|d| d.get(i).cloned().unwrap_or_default())]).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    search_bar().placeholder(copy::SE_HINT()).scopes(split(copy::SE_SCOPES())).scope_label(copy::SE_SCOPE()).submit(copy::SE_GO()).recent_heading(copy::SE_RECENT()).recent(props.recent).clear(copy::SE_CLEAR())
                        .variant(Prop::bind(move || match props.variant.get() { ServiceSearchVariant::Docked => SearchBarVariant::Docked, ServiceSearchVariant::Inset => SearchBarVariant::Inset }))
                        .on_search(move |e: &SearchBarEvent| { let SearchBarEvent::Search(s, q) = e; query.set(SharedString::from(q.clone())); cx.emit(ServiceSearchEvent::Search(*s, q.clone())) })
                )
                .child(
                    data_table().label(copy::SE_RESULTS()).columns(split(copy::SE_COLUMNS())).rows(Prop::bind(rows)).empty(copy::SE_NONE()).sort(copy::SE_SORT()).size(Size::Small)
                        .on_select(move |i: &u32| if let Some(n) = shown().get(*i as usize) { cx.emit(ServiceSearchEvent::Open(*n as u32)) })
                )
        })
    })
}
