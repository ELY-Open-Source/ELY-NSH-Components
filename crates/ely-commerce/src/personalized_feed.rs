//! 0624 PersonalizedFeed: products picked for this shopper, tabbed for you, new and deals, each with why it was picked, loading more at the foot. (compose bb3b4726)

use ely_nsh_base::{InfiniteScrollVariant, StackVariant, infinite_scroll, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PersonalizedFeed`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PersonalizedFeedProps {
    /// Each product's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Why each was picked.
    #[prop(default)]
    pub reasons: Prop<Vec<SharedString>>,
    /// More are loading.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// A ledger or plain list.
    #[prop(default)]
    pub variant: Prop<PersonalizedFeedVariant>,
}

/// The looks of [`PersonalizedFeed`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PersonalizedFeedVariant {
    /// A ruled ledger.
    #[default]
    Ledger,
    /// A plain list.
    Plain,
}

/// What a [`PersonalizedFeed`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PersonalizedFeedEvent {
    /// Another tab was picked.
    #[args(tab)]
    Tab(u32),
    /// More were asked for.
    More,
}

/// products picked for this shopper, tabbed for you, new and deals, each with why it was picked, loading more at the foot.
#[component]
pub fn PersonalizedFeed(props: PersonalizedFeedProps, cx: Scope<PersonalizedFeedEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let tab = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::PF_TABS()).items(split(copy::PF_TAB_NAMES())).current(Prop::bind(move || tab.get()))
                        .on_change(move |i: &u32| { tab.set(*i); cx.emit(PersonalizedFeedEvent::Tab(*i)) })
                )
                .child(
                    infinite_scroll().label(copy::PF_LABEL()).rows(props.names).details(props.reasons).labels(split(copy::PF_LABELS())).loading(props.loading).error(copy::PF_ERROR())
                        .variant(Prop::bind(move || match props.variant.get() { PersonalizedFeedVariant::Ledger => InfiniteScrollVariant::Ledger, PersonalizedFeedVariant::Plain => InfiniteScrollVariant::Plain }))
                        .on_more(move || cx.emit(PersonalizedFeedEvent::More))
                )
        })
    })
}
