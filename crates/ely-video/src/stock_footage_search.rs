//! 1441 StockFootageSearch: searching stock footage: a search with scopes and recent searches, and the results as pictures with their length. (compose dd463052)

use ely_nsh_base::{ImageGalleryVariant, SearchBarEvent, SearchBarVariant, StackVariant, image_gallery, search_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StockFootageSearch`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StockFootageSearchProps {
    /// Recent searches, newest first.
    #[prop(default)]
    pub recent: Prop<Vec<SharedString>>,
    /// The result pictures.
    #[prop(default)]
    pub results: Prop<Vec<SharedString>>,
    /// Each result's caption.
    #[prop(default)]
    pub captions: Prop<Vec<SharedString>>,
    /// A grid or strip.
    #[prop(default)]
    pub variant: Prop<StockFootageSearchVariant>,
}

/// The looks of [`StockFootageSearch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StockFootageSearchVariant {
    /// A grid.
    #[default]
    Grid,
    /// A strip.
    Strip,
}

/// What a [`StockFootageSearch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StockFootageSearchEvent {
    /// A search was run.
    #[args(scope, query)]
    Search(u32, String),
    /// A result was opened.
    #[args(result)]
    Open(u32),
}

/// searching stock footage: a search with scopes and recent searches, and the results as pictures with their length.
#[component]
pub fn StockFootageSearch(props: StockFootageSearchProps, cx: Scope<StockFootageSearchEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    search_bar().placeholder(copy::SF_PLACEHOLDER()).scopes(split(copy::SF_SCOPES())).scope_label(copy::SF_SCOPE()).submit(copy::SF_SUBMIT()).recent_heading(copy::SF_RECENT()).recent(props.recent).clear(copy::SF_CLEAR()).variant(SearchBarVariant::Inset)
                        .on_search(move |e: &SearchBarEvent| { let SearchBarEvent::Search(s, q) = e; cx.emit(StockFootageSearchEvent::Search(*s, q.clone())) })
                )
                .child(
                    image_gallery().label(copy::SF_RESULTS()).images(props.results).captions(props.captions).labels(split(copy::SF_KEYS()))
                        .variant(Prop::bind(move || match props.variant.get() { StockFootageSearchVariant::Grid => ImageGalleryVariant::Grid, StockFootageSearchVariant::Strip => ImageGalleryVariant::Strip }))
                        .on_open(move |i: &u32| cx.emit(StockFootageSearchEvent::Open(*i)))
                )
        })
    })
}
