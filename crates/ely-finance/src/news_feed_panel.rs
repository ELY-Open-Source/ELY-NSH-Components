//! 0426 NewsFeedPanel: headlines streaming in by source and time, unread ones counted on the fresh bar; the scope between all and the watchlist. (compose b5d59089)

use ely_nsh_base::{FeedVariant, Size, StackVariant, feed, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NewsFeedPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NewsFeedPanelProps {
    /// The source per headline.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// Headlines, newest first.
    #[prop(default)]
    pub headlines: Prop<Vec<SharedString>>,
    /// When each was published.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Headlines not yet revealed.
    #[prop(default)]
    pub unread: Prop<u32>,
    /// Stream or cards.
    #[prop(default)]
    pub variant: Prop<NewsFeedPanelVariant>,
}

/// The looks of [`NewsFeedPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NewsFeedPanelVariant {
    /// A ruled stream.
    #[default]
    Stream,
    /// One card per headline.
    Cards,
}

/// What a [`NewsFeedPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NewsFeedPanelEvent {
    /// All or watchlist was chosen.
    #[args(index)]
    Scope(u32),
    /// The unread were revealed.
    Reveal,
    /// Older headlines were asked for.
    More,
}

/// headlines streaming in by source and time, unread ones counted on the fresh bar; the scope between all and the watchlist.
#[component]
pub fn NewsFeedPanel(props: NewsFeedPanelProps, cx: Scope<NewsFeedPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let scope = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::NF_SCOPE()).items(ely_nsh_base::copy::parts(copy::NF_SCOPES()).into_iter().map(SharedString::from).collect::<Vec<_>>()).value(Prop::bind(move || scope.get())).size(Size::Small)
                        .on_change(move |i: &u32| { scope.set(*i); cx.emit(NewsFeedPanelEvent::Scope(*i)); })
                )
                .child(
                    feed().label(copy::NF_TITLE()).authors(props.sources).posts(props.headlines).times(props.times).more(copy::NF_MORE()).fresh(copy::NF_FRESH()).unread(props.unread)
                        .variant(Prop::bind(move || match props.variant.get() { NewsFeedPanelVariant::Stream => FeedVariant::Stream, NewsFeedPanelVariant::Cards => FeedVariant::Cards }))
                        .on_reveal(move || cx.emit(NewsFeedPanelEvent::Reveal))
                        .on_more(move || cx.emit(NewsFeedPanelEvent::More))
                )
        })
    })
}
