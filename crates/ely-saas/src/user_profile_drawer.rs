//! 1089 UserProfileDrawer: a member's profile in a side drawer: their card with presence, their email, role, join date and last activity, a role menu, and a key to deactivate. (compose 3f0af7ff)

use ely_nsh_base::{AvatarVariant, ButtonVariant, DescriptionListVariant, DrawerVariant, HeadingVariant, Size, StatusDotVariant, avatar, button, description_list, drawer, dropdown_menu, heading, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`UserProfileDrawer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct UserProfileDrawerProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The member.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Their photo; empty shows initials.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Their email, team, joined date and last activity.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// Their role: 0 owner, 1 admin, 2 member, 3 guest.
    #[prop(default)]
    pub role: Prop<u32>,
    /// Their presence: 0 online, 1 away, 2 busy, 3 offline.
    #[prop(default)]
    pub presence: Prop<u32>,
    /// From the right, left or bottom.
    #[prop(default)]
    pub variant: Prop<UserProfileDrawerVariant>,
}

/// The looks of [`UserProfileDrawer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum UserProfileDrawerVariant {
    /// From the right.
    #[default]
    Right,
    /// From the left.
    Left,
    /// From the bottom.
    Bottom,
}

/// What a [`UserProfileDrawer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UserProfileDrawerEvent {
    /// Another role was chosen.
    #[args(role)]
    Role(u32),
    /// Deactivating was asked for.
    Deactivate,
    /// The drawer was closed.
    Close,
}

/// a member's profile in a side drawer: their card with presence, their email, role, join date and last activity, a role menu, and a key to deactivate.
#[component]
pub fn UserProfileDrawer(props: UserProfileDrawerProps, cx: Scope<UserProfileDrawerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            drawer().open(props.open).title(copy::UP_TITLE()).close(copy::UP_CLOSE()).grabber(copy::UP_GRAB())
                .variant(Prop::bind(move || match props.variant.get() { UserProfileDrawerVariant::Right => DrawerVariant::Right, UserProfileDrawerVariant::Left => DrawerVariant::Left, UserProfileDrawerVariant::Bottom => DrawerVariant::Bottom }))
                .on_close(move || cx.emit(UserProfileDrawerEvent::Close))
                .child(
                    avatar().name(props.name).src(props.src).variant(AvatarVariant::Square).size(Size::Large)
                )
                .child(
                    heading().text(props.name).variant(HeadingVariant::Section)
                )
                .child(
                    status_dot().label(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::UP_PRESENCE()).into_iter().nth(props.presence.get() as usize).unwrap_or_default())))
                        .variant(Prop::bind(move || match props.presence.get() { 0 => StatusDotVariant::Online, 1 => StatusDotVariant::Idle, 2 => StatusDotVariant::Busy, _ => StatusDotVariant::Offline }))
                )
                .child(
                    description_list().title(copy::UP_DETAILS()).terms(split(copy::UP_TERMS())).details(props.facts).variant(DescriptionListVariant::Rows)
                )
                .child(
                    dropdown_menu().label(copy::UP_ROLE()).trigger(copy::UP_CHANGE()).items(split(copy::UP_ROLES())).value(props.role).checked(copy::UP_CHECKED()).size(Size::Small)
                        .on_change(move |i: &u32| cx.emit(UserProfileDrawerEvent::Role(*i)))
                )
                .child(
                    button().label(copy::UP_DEACTIVATE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(UserProfileDrawerEvent::Deactivate))
                )
        })
    })
}
