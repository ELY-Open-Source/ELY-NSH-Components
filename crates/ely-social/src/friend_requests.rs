//! 1897 FriendRequests: the friend requests waiting: their count lit on the heading, then each person with their mutual friends and accept and decline keys. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, ButtonVariant, CardVariant, HeadingVariant, IndicatorVariant, Size, StackVariant, avatar, button, card, heading, indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FriendRequests`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FriendRequestsProps {
    /// Who asked.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// How many friends each shares with you.
    #[prop(default)]
    pub mutual: Prop<Vec<u32>>,
    /// Cards or plain rows.
    #[prop(default)]
    pub variant: Prop<FriendRequestsVariant>,
}

/// The looks of [`FriendRequests`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FriendRequestsVariant {
    /// Cards.
    #[default]
    Card,
    /// Plain rows.
    Plain,
}

/// What a [`FriendRequests`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FriendRequestsEvent {
    /// A request was accepted.
    #[args(request)]
    Accept(u32),
    /// A request was declined.
    #[args(request)]
    Decline(u32),
}

/// the friend requests waiting: their count lit on the heading, then each person with their mutual friends and accept and decline keys.
#[component]
pub fn FriendRequests(props: FriendRequestsProps, cx: Scope<FriendRequestsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let cards = dynamic(move || stack().variant(StackVariant::Column).children(props.names.get().into_iter().enumerate().map(move |(i, n)| { let i = i as u32;
              card().title(n.clone()).body(SharedString::from(copy::FR_MUTUAL().replace("{n}", &props.mutual.with(|m| m.get(i as usize).copied().unwrap_or(0)).to_string())))
                .variant(match props.variant.get() { FriendRequestsVariant::Card => CardVariant::Outline, FriendRequestsVariant::Plain => CardVariant::Rail })
                .child(stack().variant(StackVariant::Row)
                  .child(avatar().name(n).variant(AvatarVariant::Square).size(Size::Small))
                  .child(button().label(copy::FR_ACCEPT()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(FriendRequestsEvent::Accept(i))))
                  .child(button().label(copy::FR_DECLINE()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(FriendRequestsEvent::Decline(i))))) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::FR_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            indicator().label(copy::FR_COUNT()).count(Prop::bind(move || props.names.with(|n| n.len() as u32))).max(99u32).announce(copy::FR_SAY()).variant(IndicatorVariant::Count)
                        )
                )
                .child(
                    cards
                )
        })
    })
}
