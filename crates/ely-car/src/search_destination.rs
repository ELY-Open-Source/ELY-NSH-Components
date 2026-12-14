//! 1635 SearchDestination: where to: a search for an address or place, scoped to everywhere, along the route or saved places, with recent searches under it. (compose eaaaed5c)

use ely_nsh_base::{SearchBarEvent, SearchBarVariant, search_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SearchDestination`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SearchDestinationProps {
    /// Recent searches, newest first.
    #[prop(default)]
    pub recent: Prop<Vec<SharedString>>,
    /// A docked or inset bar.
    #[prop(default)]
    pub variant: Prop<SearchDestinationVariant>,
}

/// The looks of [`SearchDestination`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SearchDestinationVariant {
    /// A docked bar.
    #[default]
    Docked,
    /// An inset bar.
    Inset,
}

/// What a [`SearchDestination`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SearchDestinationEvent {
    /// A search was made in a scope.
    #[args(scope, query)]
    Search(u32, String),
}

/// where to: a search for an address or place, scoped to everywhere, along the route or saved places, with recent searches under it.
#[component]
pub fn SearchDestination(props: SearchDestinationProps, cx: Scope<SearchDestinationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            search_bar().placeholder(copy::SD_PLACEHOLDER()).scopes(split(copy::SD_SCOPES())).scope_label(copy::SD_SCOPE()).submit(copy::SD_GO()).recent_heading(copy::SD_RECENT()).recent(props.recent).clear(copy::SD_CLEAR())
                .variant(Prop::bind(move || match props.variant.get() { SearchDestinationVariant::Docked => SearchBarVariant::Docked, SearchDestinationVariant::Inset => SearchBarVariant::Inset }))
                .on_search(move |e: &SearchBarEvent| { let SearchBarEvent::Search(s, q) = e; cx.emit(SearchDestinationEvent::Search(*s, q.clone())) })
        })
    })
}
