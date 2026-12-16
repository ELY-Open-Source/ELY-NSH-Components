//! 2573 VectorSearchTest: trying a vector search: a query against a picked collection, the nearest results plotted near the query, and the results with their scores. (compose 20975926)

use ely_nsh_base::{ScatterChartVariant, SearchBarEvent, SearchBarVariant, Size, StackVariant, list, scatter_chart, search_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VectorSearchTest`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VectorSearchTestProps {
    /// The collections to search.
    #[prop(default)]
    pub collections: Prop<Vec<SharedString>>,
    /// Each point: series, x, y.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// The nearest results.
    #[prop(default)]
    pub results: Prop<Vec<SharedString>>,
    /// Each result's score.
    #[prop(default)]
    pub scores: Prop<Vec<SharedString>>,
    /// Points or bubbles.
    #[prop(default)]
    pub variant: Prop<VectorSearchTestVariant>,
}

/// The looks of [`VectorSearchTest`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VectorSearchTestVariant {
    /// Points.
    #[default]
    Scatter,
    /// Bubbles.
    Bubble,
}

/// What a [`VectorSearchTest`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VectorSearchTestEvent {
    /// A search was run.
    #[args(collection, query)]
    Search(u32, String),
}

/// trying a vector search: a query against a picked collection, the nearest results plotted near the query, and the results with their scores.
#[component]
pub fn VectorSearchTest(props: VectorSearchTestProps, cx: Scope<VectorSearchTestEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    search_bar().placeholder(copy::VS_HINT()).scopes(props.collections).scope_label(copy::VS_SCOPES()).submit(copy::VS_SEARCH()).recent_heading(copy::VS_RECENT()).clear(copy::VS_CLEAR()).variant(SearchBarVariant::Docked)
                        .on_search(move |e: &SearchBarEvent| { let SearchBarEvent::Search(c, q) = e; cx.emit(VectorSearchTestEvent::Search(*c, q.clone())) })
                )
                .child(
                    scatter_chart().label(copy::VS_MAP()).series(split(copy::VS_SERIES())).points(props.points).units(split(copy::VS_AXES()))
                        .variant(Prop::bind(move || match props.variant.get() { VectorSearchTestVariant::Scatter => ScatterChartVariant::Scatter, VectorSearchTestVariant::Bubble => ScatterChartVariant::Bubble }))
                )
                .child(
                    list().label(copy::VS_RESULTS()).items(props.results).descriptions(props.scores).empty(copy::VS_EMPTY()).size(Size::Small)
                )
        })
    })
}
