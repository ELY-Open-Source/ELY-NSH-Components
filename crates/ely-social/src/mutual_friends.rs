//! 1888 MutualFriends: the friends two people share: a sentence naming the first few with the rest counted, their avatars, and a key that opens the full list in a drawer. (compose 514165b9)

use ely_nsh_base::{AvatarGroupVariant, ButtonVariant, DrawerVariant, HighlightVariant, ListVariant, Size, StackVariant, avatar_group, button, drawer, highlight, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MutualFriends`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MutualFriendsProps {
    /// The shared friends.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Stacked or in a row.
    #[prop(default)]
    pub variant: Prop<MutualFriendsVariant>,
}

/// The looks of [`MutualFriends`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MutualFriendsVariant {
    /// Stacked avatars.
    #[default]
    Stack,
    /// Avatars in a row.
    Row,
}

/// What a [`MutualFriends`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MutualFriendsEvent {
    /// The full list was opened.
    Open,
}

/// the friends two people share: a sentence naming the first few with the rest counted, their avatars, and a key that opens the full list in a drawer.
#[component]
pub fn MutualFriends(props: MutualFriendsProps, cx: Scope<MutualFriendsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let open = signal(false);
            let sentence = move || props.names.with(|n| match n.len() { 0 => SharedString::from(copy::MF_NONE()), 1 => SharedString::from(copy::MF_ONE().replace("{a}", &n[0])), _ => SharedString::from(copy::MF_MANY().replace("{a}", &n[0]).replace("{b}", &n[1]).replace("{n}", &(n.len() - 2).to_string())) });
            stack().variant(StackVariant::Column)
                .child(
                    highlight().text(Prop::bind(sentence)).query(Prop::bind(move || props.names.with(|n| n.first().cloned().unwrap_or_default()))).variant(HighlightVariant::Underline)
                )
                .child(
                    avatar_group().names(props.names).label(copy::MF_LABEL()).max(5u32).overflow(copy::MF_OVERFLOW()).more(copy::MF_MORE()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { MutualFriendsVariant::Stack => AvatarGroupVariant::Stack, MutualFriendsVariant::Row => AvatarGroupVariant::Row }))
                )
                .child(
                    button().label(copy::MF_ALL()).variant(ButtonVariant::Link).size(Size::Small).on_press(move || { open.set(true); cx.emit(MutualFriendsEvent::Open) })
                )
                .child(
                    drawer().open(open).title(copy::MF_TITLE()).close(copy::MF_CLOSE()).grabber(copy::MF_GRABBER()).variant(DrawerVariant::Bottom).on_close(move || open.set(false))
                        .child(
                            list().label(copy::MF_TITLE()).items(props.names).empty(copy::MF_NONE()).variant(ListVariant::Rows)
                        )
                )
        })
    })
}
