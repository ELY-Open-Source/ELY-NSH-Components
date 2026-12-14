//! 2582 WebSearchResults: what a web search found: the query, then each result with its title as a link, its address and a passage from it. (compose 56501100)

use ely_nsh_base::{CodeVariant, HeadingVariant, HighlightVariant, LinkVariant, Size, StackVariant, code, heading, highlight, link, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WebSearchResults`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WebSearchResultsProps {
    /// The query.
    #[prop(default)]
    pub query: Prop<SharedString>,
    /// Each result's title.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each result's address.
    #[prop(default)]
    pub urls: Prop<Vec<SharedString>>,
    /// A passage from each.
    #[prop(default)]
    pub snippets: Prop<Vec<SharedString>>,
    /// Inline or external links.
    #[prop(default)]
    pub variant: Prop<WebSearchResultsVariant>,
}

/// The looks of [`WebSearchResults`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WebSearchResultsVariant {
    /// External links.
    #[default]
    External,
    /// Inline links.
    Inline,
}

/// What a [`WebSearchResults`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WebSearchResultsEvent {
    /// A result was opened.
    #[args(result)]
    Open(u32),
    /// A search was run.
    #[args(query)]
    Search(String),
}

/// what a web search found: the query, then each result with its title as a link, its address and a passage from it.
#[component]
pub fn WebSearchResults(props: WebSearchResultsProps, cx: Scope<WebSearchResultsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = move |v: Prop<Vec<SharedString>>, i: usize| v.with(|l| l.get(i).cloned().unwrap_or_default());
            let hits = dynamic(move || stack().variant(StackVariant::Column).children(props.titles.get().into_iter().enumerate().map(move |(i, t)|
              stack().variant(StackVariant::Column)
                .child(link().text(t).href(at(props.urls, i))
                  .variant(match props.variant.get() { WebSearchResultsVariant::External => LinkVariant::External, WebSearchResultsVariant::Inline => LinkVariant::Inline })
                  .on_press(move || cx.emit(WebSearchResultsEvent::Open(i as u32))))
                .child(code().text(at(props.urls, i)).variant(CodeVariant::Muted))
                .child(highlight().text(at(props.snippets, i)).query(props.query.get()).variant(HighlightVariant::Underline)).into_element()).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::WS_SEARCH()).value(props.query).placeholder(copy::WS_HINT()).clear(copy::WS_CLEAR()).size(Size::Small).on_submit(move |q: &String| cx.emit(WebSearchResultsEvent::Search(q.clone())))
                )
                .child(
                    heading().text(copy::WS_TITLE()).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || SharedString::from(props.titles.with(|t| t.len()).to_string())))
                )
                .child(
                    hits
                )
        })
    })
}
