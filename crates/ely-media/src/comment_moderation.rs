//! 2026 CommentModeration: comments waiting on a creator: a filter for held, reported or all, the chosen comment's thread with reply and resolve, and approve, hide and ban keys. (compose 91068e5b)

use ely_nsh_base::{ButtonGroupVariant, CommentThreadVariant, SegmentedControlVariant, Size, StackVariant, button_group, comment_thread, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CommentModeration`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CommentModerationProps {
    /// Each comment's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The comments.
    #[prop(default)]
    pub comments: Prop<Vec<SharedString>>,
    /// Each comment's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A thread or margin.
    #[prop(default)]
    pub variant: Prop<CommentModerationVariant>,
}

/// The looks of [`CommentModeration`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CommentModerationVariant {
    /// A thread.
    #[default]
    Thread,
    /// A margin.
    Margin,
}

/// What a [`CommentModeration`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommentModerationEvent {
    /// The filter changed.
    #[args(filter)]
    Filter(u32),
    /// A key was pressed: 0 approve, 1 hide, 2 ban.
    #[args(action)]
    Act(u32),
    /// A reply was sent.
    #[args(text)]
    Reply(String),
}

/// comments waiting on a creator: a filter for held, reported or all, the chosen comment's thread with reply and resolve, and approve, hide and ban keys.
#[component]
pub fn CommentModeration(props: CommentModerationProps, cx: Scope<CommentModerationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let filter = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::MO_FILTER()).items(split(copy::MO_FILTERS())).value(Prop::bind(move || filter.get())).variant(SegmentedControlVariant::Outline).size(Size::Small)
                        .on_change(move |i: &u32| { filter.set(*i); cx.emit(CommentModerationEvent::Filter(*i)) })
                )
                .child(
                    comment_thread().label(copy::MO_THREAD()).authors(props.authors).comments(props.comments).times(props.times).labels(split(copy::MO_THREAD_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { CommentModerationVariant::Thread => CommentThreadVariant::Thread, CommentModerationVariant::Margin => CommentThreadVariant::Margin }))
                        .on_reply(move |v: &String| cx.emit(CommentModerationEvent::Reply(v.clone())))
                )
                .child(
                    button_group().label(copy::MO_ACTIONS()).items(split(copy::MO_KEYS())).variant(ButtonGroupVariant::Outline).size(Size::Small)
                        .on_press(move |i: &u32| cx.emit(CommentModerationEvent::Act(*i)))
                )
        })
    })
}
