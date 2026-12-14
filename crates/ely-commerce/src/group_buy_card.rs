//! 0673 GroupBuyCard: a group deal: the group price against the solo price, who has joined as avatars, how many more are needed, time left, and keys to join or invite. (compose bb3b4726)

use ely_nsh_base::{AvatarGroupVariant, ButtonVariant, CardVariant, CountdownVariant, HeadingVariant, Size, StackVariant, TextVariant, avatar_group, button, card, countdown, heading, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GroupBuyCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GroupBuyCardProps {
    /// Who has joined.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// How many the group needs.
    #[prop(default)]
    pub needed: Prop<u32>,
    /// When the group closes, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub ends: Prop<f64>,
    /// The group price.
    #[prop(default)]
    pub price: Prop<SharedString>,
    /// The price alone.
    #[prop(default)]
    pub solo: Prop<SharedString>,
    /// Avatars stacked or in a row.
    #[prop(default)]
    pub variant: Prop<GroupBuyCardVariant>,
}

/// The looks of [`GroupBuyCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GroupBuyCardVariant {
    /// Avatars stacked.
    #[default]
    Stack,
    /// Avatars in a row.
    Row,
}

/// What a [`GroupBuyCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GroupBuyCardEvent {
    /// The group was joined.
    Join,
    /// Inviting others was asked for.
    Invite,
}

/// a group deal: the group price against the solo price, who has joined as avatars, how many more are needed, time left, and keys to join or invite.
#[component]
pub fn GroupBuyCard(props: GroupBuyCardProps, cx: Scope<GroupBuyCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let short = move || props.needed.get().saturating_sub(props.names.with(|n| n.len() as u32));
            card().title(copy::GB_TITLE()).variant(CardVariant::Outline)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.price).variant(HeadingVariant::Title)
                        )
                        .child(
                            text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::GB_SOLO().replace("{price}", &props.solo.get()))))
                        )
                )
                .child(
                    avatar_group().names(props.names).label(copy::GB_JOINED()).max(5).overflow(copy::GB_OVERFLOW()).more(copy::GB_MORE())
                        .variant(Prop::bind(move || match props.variant.get() { GroupBuyCardVariant::Stack => AvatarGroupVariant::Stack, GroupBuyCardVariant::Row => AvatarGroupVariant::Row }))
                )
                .child(
                    text().variant(TextVariant::Body).text(Prop::bind(move || SharedString::from(if short() == 0 { copy::GB_FULL().to_string() } else { copy::GB_NEED().replace("{n}", &short().to_string()) })))
                )
                .child(
                    countdown().label(copy::GB_CLOSES()).target(props.ends).units(split(copy::GB_UNITS())).done(copy::GB_CLOSED()).variant(CountdownVariant::Inline).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::GB_JOIN()).variant(ButtonVariant::Primary).on_press(move || cx.emit(GroupBuyCardEvent::Join))
                        )
                        .child(
                            button().label(copy::GB_INVITE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(GroupBuyCardEvent::Invite))
                        )
                )
        })
    })
}
