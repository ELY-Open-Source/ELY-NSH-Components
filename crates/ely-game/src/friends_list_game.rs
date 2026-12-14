//! 2130 FriendsListGame: friends in the game's own list: a search, everyone online with what they are playing, a key to join those in a match and to invite the rest, and the offline ones below. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CaptionVariant, SearchFieldVariant, Size, StackVariant, StatusDotVariant, button, caption, label, search_field, stack, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FriendsListGame`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FriendsListGameProps {
    /// The friends.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// What each is doing; empty for offline.
    #[prop(default)]
    pub playing: Prop<Vec<SharedString>>,
    /// The friends in a match that can be joined.
    #[prop(default)]
    pub joinable: Prop<Vec<u32>>,
    /// Outline or quiet search.
    #[prop(default)]
    pub variant: Prop<FriendsListGameVariant>,
}

/// The looks of [`FriendsListGame`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FriendsListGameVariant {
    /// Outline search.
    #[default]
    Outline,
    /// Quiet search.
    Quiet,
}

/// What a [`FriendsListGame`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FriendsListGameEvent {
    /// A friend's match was joined.
    #[args(friend)]
    Join(u32),
    /// A friend was invited.
    #[args(friend)]
    Invite(u32),
}

/// friends in the game's own list: a search, everyone online with what they are playing, a key to join those in a match and to invite the rest, and the offline ones below.
#[component]
pub fn FriendsListGame(props: FriendsListGameProps, cx: Scope<FriendsListGameEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.names.get().into_iter().enumerate().filter(|(_, n)| query.with(|q| q.is_empty() || n.to_lowercase().contains(&q.to_lowercase()))).map(move |(i, n)| { let k = i as u32;
              let doing = props.playing.with(|p| p.get(i).cloned().unwrap_or_default());
              let join = props.joinable.with(|j| j.contains(&k));
              stack().variant(StackVariant::Row)
                .child(status_dot().label(SharedString::from(if doing.is_empty() { copy::FG_OFFLINE() } else { copy::FG_ONLINE() })).variant(if doing.is_empty() { StatusDotVariant::Offline } else { StatusDotVariant::Online }).size(Size::Small))
                .child(label().text(n.clone()).note(if doing.is_empty() { SharedString::from(copy::FG_OFFLINE()) } else { doing.clone() }))
                .child(button().label(if join { copy::FG_JOIN() } else { copy::FG_INVITE() }).variant(if join { ButtonVariant::Primary } else { ButtonVariant::Outline }).size(Size::Small).disabled(doing.is_empty())
                  .on_press(move || if join { cx.emit(FriendsListGameEvent::Join(k)) } else { cx.emit(FriendsListGameEvent::Invite(k)) }))
                .into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::FG_SEARCH()).placeholder(copy::FG_HINT()).clear(copy::FG_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone()))
                        .variant(Prop::bind(move || match props.variant.get() { FriendsListGameVariant::Outline => SearchFieldVariant::Outline, FriendsListGameVariant::Quiet => SearchFieldVariant::Quiet }))
                )
                .child(
                    caption().variant(CaptionVariant::Note)
                        .text(Prop::bind(move || SharedString::from(copy::FG_COUNT().replace("{n}", &props.playing.with(|p| p.iter().filter(|x| !x.is_empty()).count()).to_string()))))
                )
                .child(
                    rows
                )
        })
    })
}
