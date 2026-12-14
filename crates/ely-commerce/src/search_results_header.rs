//! 0610 SearchResultsHeader: the head of the results: what was searched and how many came back, the sort, a grid or list switch, and the filters in force as removable chips. (compose bb3b4726)

use ely_nsh_base::{FilterBarVariant, HeadingVariant, Size, SortMenuEvent, SortMenuVariant, StackVariant, filter_bar, heading, segmented_control, sort_menu, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SearchResultsHeader`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SearchResultsHeaderProps {
    /// What was searched.
    #[prop(default)]
    pub query: Prop<SharedString>,
    /// How many results came back.
    #[prop(default)]
    pub results: Prop<u32>,
    /// The filters in force.
    #[prop(default)]
    pub filters: Prop<Vec<SharedString>>,
    /// A strip or a tray of filters.
    #[prop(default)]
    pub variant: Prop<SearchResultsHeaderVariant>,
}

/// The looks of [`SearchResultsHeader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SearchResultsHeaderVariant {
    /// Filters in a strip.
    #[default]
    Strip,
    /// Filters in a tray.
    Tray,
}

/// What a [`SearchResultsHeader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SearchResultsHeaderEvent {
    /// The sort was changed.
    #[args(key, ascending)]
    Sort(u32, bool),
    /// Grid or list was picked.
    #[args(view)]
    View(u32),
    /// A filter was removed.
    #[args(index)]
    Remove(u32),
    /// Every filter was removed.
    Clear,
}

/// the head of the results: what was searched and how many came back, the sort, a grid or list switch, and the filters in force as removable chips.
#[component]
pub fn SearchResultsHeader(props: SearchResultsHeaderProps, cx: Scope<SearchResultsHeaderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let view = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().variant(HeadingVariant::Title).text(Prop::bind(move || SharedString::from(copy::SR_FOR().replace("{query}", &props.query.get()))))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            sort_menu().label(copy::SR_SORT()).keys(split(copy::SR_KEYS())).ascending(copy::SR_UP()).descending(copy::SR_DOWN()).trigger(copy::SR_TRIGGER()).variant(SortMenuVariant::Field)
                                .on_change(move |e: &SortMenuEvent| { let SortMenuEvent::Change(k, up) = e; cx.emit(SearchResultsHeaderEvent::Sort(*k, *up)) })
                        )
                        .child(
                            segmented_control().label(copy::SR_VIEW()).items(split(copy::SR_VIEWS())).value(Prop::bind(move || view.get())).size(Size::Small)
                                .on_change(move |i: &u32| { view.set(*i); cx.emit(SearchResultsHeaderEvent::View(*i)) })
                        )
                )
                .child(
                    filter_bar().label(copy::SR_FILTERS()).filters(props.filters).add(copy::SR_ADD()).clear(copy::SR_CLEAR()).remove(copy::SR_REMOVE()).count(copy::SR_COUNT()).results(props.results)
                        .variant(Prop::bind(move || match props.variant.get() { SearchResultsHeaderVariant::Strip => FilterBarVariant::Strip, SearchResultsHeaderVariant::Tray => FilterBarVariant::Tray }))
                        .on_remove(move |i: &u32| cx.emit(SearchResultsHeaderEvent::Remove(*i))).on_clear(move || cx.emit(SearchResultsHeaderEvent::Clear))
                )
        })
    })
}
