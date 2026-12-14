//! 1974 TopicFollow: the topics a reader follows: chips to follow or drop each, a count of those followed, and a notice when one is added. (compose 91068e5b)

use ely_nsh_base::{CaptionVariant, ChipSelectVariant, StackVariant, ToastVariant, caption, chip_select, stack, toast};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TopicFollow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TopicFollowProps {
    /// The topics on offer.
    #[prop(default)]
    pub topics: Prop<Vec<SharedString>>,
    /// Those followed.
    #[prop(default)]
    pub followed: Prop<Vec<SharedString>>,
    /// Outline or accent chips.
    #[prop(default)]
    pub variant: Prop<TopicFollowVariant>,
}

/// The looks of [`TopicFollow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TopicFollowVariant {
    /// Outline chips.
    #[default]
    Outline,
    /// Accent chips.
    Accent,
}

/// What a [`TopicFollow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TopicFollowEvent {
    /// The followed topics changed.
    #[args(followed)]
    Change(Vec<String>),
}

/// the topics a reader follows: chips to follow or drop each, a count of those followed, and a notice when one is added.
#[component]
pub fn TopicFollow(props: TopicFollowProps, cx: Scope<TopicFollowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let on = signal(props.followed.get_untracked().into_iter().map(|s| s.to_string()).collect::<Vec<String>>());
            effect(move || on.set(props.followed.get().into_iter().map(|s| s.to_string()).collect::<Vec<String>>()));
            let notice = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    chip_select().label(copy::TF_LABEL()).items(props.topics)
                        .value(Prop::bind(move || on.get().into_iter().map(SharedString::from).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { TopicFollowVariant::Outline => ChipSelectVariant::Outline, TopicFollowVariant::Accent => ChipSelectVariant::Accent }))
                        .on_change(move |v: &Vec<String>| { let grew = v.len() > on.get_untracked().len(); on.set(v.clone()); notice.set(grew); cx.emit(TopicFollowEvent::Change(v.clone())) })
                )
                .child(
                    caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::TF_COUNT().replace("{n}", &on.with(|o| o.len()).to_string()))))
                )
                .child(
                    toast().open(Prop::bind(move || notice.get())).title(copy::TF_ADDED()).dismiss(copy::TF_DISMISS()).variant(ToastVariant::Snack).on_close(move || notice.set(false))
                )
        })
    })
}
