//! 1466 CommentThreadTimeline: comments along the cut: a rail with a mark at each comment, and the thread of the one chosen with reply and resolve. (compose dd463052)

use ely_nsh_base::{CommentThreadVariant, ScrubberVariant, StackVariant, comment_thread, scrubber, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CommentThreadTimeline`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CommentThreadTimelineProps {
    /// The cut's length in seconds.
    #[prop(default)]
    pub duration: Prop<f64>,
    /// Each comment's time in seconds.
    #[prop(default)]
    pub marks: Prop<Vec<f64>>,
    /// The chosen thread's authors.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The chosen thread's comments.
    #[prop(default)]
    pub comments: Prop<Vec<SharedString>>,
    /// When each comment was written.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A thread or margin.
    #[prop(default)]
    pub variant: Prop<CommentThreadTimelineVariant>,
}

/// The looks of [`CommentThreadTimeline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CommentThreadTimelineVariant {
    /// A thread.
    #[default]
    Thread,
    /// Margin notes.
    Margin,
}

/// What a [`CommentThreadTimeline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommentThreadTimelineEvent {
    /// The rail moved.
    #[args(seconds)]
    Seek(f64),
    /// A reply was sent.
    #[args(text)]
    Reply(String),
    /// The thread was resolved.
    Resolve,
}

/// comments along the cut: a rail with a mark at each comment, and the thread of the one chosen with reply and resolve.
#[component]
pub fn CommentThreadTimeline(props: CommentThreadTimelineProps, cx: Scope<CommentThreadTimelineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    scrubber().label(copy::CO_RAIL()).duration(props.duration).marks(props.marks).buffer_label(copy::CO_LOADED()).variant(ScrubberVariant::Chapters).on_seek(move |s: &f64| cx.emit(CommentThreadTimelineEvent::Seek(*s)))
                )
                .child(
                    comment_thread().label(copy::CO_THREAD()).authors(props.authors).comments(props.comments).times(props.times).labels(split(copy::CO_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { CommentThreadTimelineVariant::Thread => CommentThreadVariant::Thread, CommentThreadTimelineVariant::Margin => CommentThreadVariant::Margin }))
                        .on_reply(move |t: &String| cx.emit(CommentThreadTimelineEvent::Reply(t.clone())))
                        .on_resolve(move || cx.emit(CommentThreadTimelineEvent::Resolve))
                )
        })
    })
}
