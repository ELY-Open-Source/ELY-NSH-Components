//! 0964 DiscussionBoard: a course forum thread: the topic, a sort by newest or most replied, the posts with their authors and times, a key that shows new ones, and a box to post a reply. (compose 06b0671c)

use ely_nsh_base::{ComposerVariant, FeedVariant, HeadingVariant, Size, StackVariant, composer, feed, heading, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DiscussionBoard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DiscussionBoardProps {
    /// The topic.
    #[prop(default)]
    pub topic: Prop<SharedString>,
    /// Each post's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The posts, newest first.
    #[prop(default)]
    pub posts: Prop<Vec<SharedString>>,
    /// Each post's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// New posts waiting.
    #[prop(default)]
    pub unread: Prop<u32>,
    /// Stream or cards.
    #[prop(default)]
    pub variant: Prop<DiscussionBoardVariant>,
}

/// The looks of [`DiscussionBoard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DiscussionBoardVariant {
    /// A stream.
    #[default]
    Stream,
    /// Cards.
    Cards,
}

/// What a [`DiscussionBoard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DiscussionBoardEvent {
    /// Another order was chosen.
    #[args(order)]
    Sort(u32),
    /// A reply was posted.
    #[args(text)]
    Post(String),
    /// Older posts were asked for.
    More,
}

/// a course forum thread: the topic, a sort by newest or most replied, the posts with their authors and times, a key that shows new ones, and a box to post a reply.
#[component]
pub fn DiscussionBoard(props: DiscussionBoardProps, cx: Scope<DiscussionBoardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let order = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.topic).variant(HeadingVariant::Section)
                        )
                        .child(
                            segmented_control().label(copy::DB_SORT()).items(split(copy::DB_ORDERS())).value(Prop::bind(move || order.get())).size(Size::Small)
                                .on_change(move |i: &u32| { order.set(*i); cx.emit(DiscussionBoardEvent::Sort(*i)) })
                        )
                )
                .child(
                    feed().label(copy::DB_LABEL()).authors(props.authors).posts(props.posts).times(props.times).more(copy::DB_MORE()).fresh(copy::DB_FRESH()).unread(props.unread)
                        .variant(Prop::bind(move || match props.variant.get() { DiscussionBoardVariant::Stream => FeedVariant::Stream, DiscussionBoardVariant::Cards => FeedVariant::Cards }))
                        .on_more(move || cx.emit(DiscussionBoardEvent::More))
                )
                .child(
                    composer().label(copy::DB_REPLY()).placeholder(copy::DB_PLACEHOLDER()).max(2000).labels(split(copy::DB_COMPOSER())).variant(ComposerVariant::Card)
                        .on_send(move |t: &String| cx.emit(DiscussionBoardEvent::Post(t.clone())))
                )
        })
    })
}
