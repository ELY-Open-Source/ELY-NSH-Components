//! 0996 InlineFeedback: suggested edits on a student's draft: the draft and the suggested version side by side or merged with the changes counted, the teacher's notes on it as a thread, and a box for a general comment. (compose 0ca0a536)

use ely_nsh_base::{CommentThreadVariant, ComposerVariant, DiffViewerVariant, StackVariant, comment_thread, composer, diff_viewer, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InlineFeedback`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InlineFeedbackProps {
    /// The student's lines.
    #[prop(default)]
    pub before: Prop<Vec<SharedString>>,
    /// The lines with the suggested edits.
    #[prop(default)]
    pub after: Prop<Vec<SharedString>>,
    /// Each note's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The notes.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// Each note's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Split or merged view.
    #[prop(default)]
    pub variant: Prop<InlineFeedbackVariant>,
}

/// The looks of [`InlineFeedback`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InlineFeedbackVariant {
    /// Side by side.
    #[default]
    Split,
    /// Merged.
    Unified,
}

/// What a [`InlineFeedback`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InlineFeedbackEvent {
    /// A general comment was sent.
    #[args(text)]
    Comment(String),
    /// The notes were marked resolved.
    Resolve,
}

/// suggested edits on a student's draft: the draft and the suggested version side by side or merged with the changes counted, the teacher's notes on it as a thread, and a box for a general comment.
#[component]
pub fn InlineFeedback(props: InlineFeedbackProps, cx: Scope<InlineFeedbackEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    diff_viewer().label(copy::IF_LABEL()).titles(split(copy::IF_TITLES())).before(props.before).after(props.after).counts(split(copy::IF_COUNTS())).modes(split(copy::IF_MODES()))
                        .variant(Prop::bind(move || match props.variant.get() { InlineFeedbackVariant::Split => DiffViewerVariant::Split, InlineFeedbackVariant::Unified => DiffViewerVariant::Unified }))
                )
                .child(
                    comment_thread().label(copy::IF_NOTES()).authors(props.authors).comments(props.notes).times(props.times).labels(split(copy::IF_THREAD())).variant(CommentThreadVariant::Margin)
                        .on_resolve(move || cx.emit(InlineFeedbackEvent::Resolve))
                )
                .child(
                    composer().label(copy::IF_COMMENT()).placeholder(copy::IF_PLACEHOLDER()).max(1000).labels(split(copy::IF_COMPOSER())).variant(ComposerVariant::Card)
                        .on_send(move |t: &String| cx.emit(InlineFeedbackEvent::Comment(t.clone())))
                )
        })
    })
}
