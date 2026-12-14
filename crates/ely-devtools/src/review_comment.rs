//! 1168 ReviewComment: a review thread pinned to code: the commented lines with the range marked, then the thread under them with reply and resolve. (compose 849b3d11)

use ely_nsh_base::{CodeBlockVariant, CommentThreadVariant, PanelVariant, code_block, comment_thread, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReviewComment`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReviewCommentProps {
    /// The file the thread is on.
    #[prop(default)]
    pub path: Prop<SharedString>,
    /// The lines around the comment.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// The lines commented on, from 1.
    #[prop(default)]
    pub marked: Prop<Vec<u32>>,
    /// Each comment's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The comments, oldest first.
    #[prop(default)]
    pub comments: Prop<Vec<SharedString>>,
    /// Each comment's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A thread or a margin note.
    #[prop(default)]
    pub variant: Prop<ReviewCommentVariant>,
}

/// The looks of [`ReviewComment`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReviewCommentVariant {
    /// A thread.
    #[default]
    Thread,
    /// A margin note.
    Margin,
}

/// What a [`ReviewComment`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReviewCommentEvent {
    /// A reply was sent.
    #[args(text)]
    Reply(String),
    /// The thread was resolved.
    Resolve,
}

/// a review thread pinned to code: the commented lines with the range marked, then the thread under them with reply and resolve.
#[component]
pub fn ReviewComment(props: ReviewCommentProps, cx: Scope<ReviewCommentEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let range = move || props.marked.with(|m| SharedString::from(copy::RC_LINES().replace("{from}", &m.iter().min().copied().unwrap_or(1).to_string()).replace("{to}", &m.iter().max().copied().unwrap_or(1).to_string())));
            panel().title(copy::RC_TITLE()).meta(Prop::bind(range)).variant(PanelVariant::Ruled)
                .child(
                    code_block().code(props.code).title(props.path).copy(copy::RC_COPY()).marked(props.marked).variant(CodeBlockVariant::Bare)
                )
                .child(
                    comment_thread().label(copy::RC_THREAD()).authors(props.authors).comments(props.comments).times(props.times).labels(split(copy::RC_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { ReviewCommentVariant::Thread => CommentThreadVariant::Thread, ReviewCommentVariant::Margin => CommentThreadVariant::Margin }))
                        .on_reply(move |t: &String| cx.emit(ReviewCommentEvent::Reply(t.clone())))
                        .on_resolve(move || cx.emit(ReviewCommentEvent::Resolve))
                )
        })
    })
}
