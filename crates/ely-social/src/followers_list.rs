//! 1896 FollowersList: the people who follow you: a search line, then each follower's avatar, name and handle with a follow-back or remove key. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, ButtonVariant, SearchFieldVariant, Size, StackVariant, avatar, button, label, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FollowersList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FollowersListProps {
    /// The followers.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each follower's handle.
    #[prop(default)]
    pub handles: Prop<Vec<SharedString>>,
    /// The indexes of those you follow back.
    #[prop(default)]
    pub following: Prop<Vec<u32>>,
    /// Round or square avatars.
    #[prop(default)]
    pub variant: Prop<FollowersListVariant>,
}

/// The looks of [`FollowersList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FollowersListVariant {
    /// Round avatars.
    #[default]
    Round,
    /// Square avatars.
    Square,
}

/// What a [`FollowersList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FollowersListEvent {
    /// A follower was followed back.
    #[args(follower)]
    Follow(u32),
    /// A follower was removed.
    #[args(follower)]
    Remove(u32),
}

/// the people who follow you: a search line, then each follower's avatar, name and handle with a follow-back or remove key.
#[component]
pub fn FollowersList(props: FollowersListProps, cx: Scope<FollowersListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(SharedString::default());
            let rows = dynamic(move || { let q = query.get().to_lowercase(); stack().variant(StackVariant::Column).children(props.names.get().into_iter().enumerate().filter(move |(_, n)| n.to_lowercase().contains(&q)).map(move |(i, n)| { let i = i as u32;
              let back = props.following.with(|f| f.contains(&i));
              stack().variant(StackVariant::Row)
                .child(avatar().name(n.clone()).size(Size::Small).variant(match props.variant.get() { FollowersListVariant::Round => AvatarVariant::Round, FollowersListVariant::Square => AvatarVariant::Square }))
                .child(label().text(n).note(props.handles.with(|h| h.get(i as usize).cloned().unwrap_or_default())))
                .child(if back { button().label(copy::FL_REMOVE()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(FollowersListEvent::Remove(i))) } else { button().label(copy::FL_BACK()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(FollowersListEvent::Follow(i))) }) })).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::FL_SEARCH()).placeholder(copy::FL_FIND()).clear(copy::FL_CLEAR()).variant(SearchFieldVariant::Outline)
                        .on_change(move |v: &String| query.set(v.clone().into()))
                )
                .child(
                    rows
                )
        })
    })
}
