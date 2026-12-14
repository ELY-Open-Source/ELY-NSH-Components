//! 2012 SubscriptionFeedList: new episodes from followed shows: a filter for all, unplayed or saved, the unplayed count, and a list that loads more as its end nears. (compose 91068e5b)

use ely_nsh_base::{IndicatorVariant, InfiniteScrollVariant, SegmentedControlVariant, Size, StackVariant, indicator, infinite_scroll, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SubscriptionFeedList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SubscriptionFeedListProps {
    /// The episodes, newest first.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each one's show and date.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// How many are unplayed.
    #[prop(default)]
    pub unplayed: Prop<u32>,
    /// More are loading.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Every episode is loaded.
    #[prop(default)]
    pub done: Prop<bool>,
    /// A ledger or plain.
    #[prop(default)]
    pub variant: Prop<SubscriptionFeedListVariant>,
}

/// The looks of [`SubscriptionFeedList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SubscriptionFeedListVariant {
    /// A ledger.
    #[default]
    Ledger,
    /// Plain.
    Plain,
}

/// What a [`SubscriptionFeedList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SubscriptionFeedListEvent {
    /// The filter changed.
    #[args(filter)]
    Filter(u32),
    /// More were asked for.
    More,
}

/// new episodes from followed shows: a filter for all, unplayed or saved, the unplayed count, and a list that loads more as its end nears.
#[component]
pub fn SubscriptionFeedList(props: SubscriptionFeedListProps, cx: Scope<SubscriptionFeedListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let filter = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::SU_FILTER()).items(split(copy::SU_FILTERS())).value(Prop::bind(move || filter.get())).variant(SegmentedControlVariant::Solid).size(Size::Small)
                                .on_change(move |i: &u32| { filter.set(*i); cx.emit(SubscriptionFeedListEvent::Filter(*i)) })
                        )
                        .child(
                            indicator().label(copy::SU_NEW()).count(props.unplayed).max(99u32).announce(copy::SU_ANNOUNCE()).variant(IndicatorVariant::Count).size(Size::Small)
                        )
                )
                .child(
                    infinite_scroll().label(copy::SU_LABEL()).rows(props.titles).details(props.details).labels(split(copy::SU_WORDS())).loading(props.loading).done(props.done).error("")
                        .variant(Prop::bind(move || match props.variant.get() { SubscriptionFeedListVariant::Ledger => InfiniteScrollVariant::Ledger, SubscriptionFeedListVariant::Plain => InfiniteScrollVariant::Plain }))
                        .on_more(move || cx.emit(SubscriptionFeedListEvent::More))
                )
        })
    })
}
