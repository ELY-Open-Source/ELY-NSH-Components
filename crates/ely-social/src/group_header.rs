//! 1900 GroupHeader: the top of a group: its cover, name, public or private stamp, who is here now with the member count, and join and invite keys. (compose 514165b9)

use ely_nsh_base::{BadgeVariant, ButtonVariant, CaptionVariant, HeadingVariant, ImageVariant, PresenceAvatarsVariant, Size, StackVariant, ToggleButtonVariant, badge, button, caption, heading, image, presence_avatars, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GroupHeader`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GroupHeaderProps {
    /// The group's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Its cover picture.
    #[prop(default)]
    pub cover: Prop<SharedString>,
    /// The members shown.
    #[prop(default)]
    pub members: Prop<Vec<SharedString>>,
    /// Each shown member's status: 0 online, 1 away, 2 busy, 3 offline.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// How many members it has.
    #[prop(default)]
    pub total: Prop<u32>,
    /// Members must be approved.
    #[prop(default)]
    pub private: Prop<bool>,
    /// Stacked avatars or a roster.
    #[prop(default)]
    pub variant: Prop<GroupHeaderVariant>,
}

/// The looks of [`GroupHeader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GroupHeaderVariant {
    /// Stacked avatars.
    #[default]
    Stack,
    /// A roster.
    Roster,
}

/// What a [`GroupHeader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GroupHeaderEvent {
    /// The join changed.
    #[args(joined)]
    Join(bool),
    /// The invite key was pressed.
    Invite,
}

/// the top of a group: its cover, name, public or private stamp, who is here now with the member count, and join and invite keys.
#[component]
pub fn GroupHeader(props: GroupHeaderProps, cx: Scope<GroupHeaderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let joined = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    image().src(props.cover).alt(copy::GH_COVER()).fallback(copy::GH_NO_COVER()).ratio(2.5).variant(ImageVariant::Bleed)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.name).variant(HeadingVariant::Title)
                        )
                        .child(
                            badge().variant(BadgeVariant::Outline).size(Size::Small).label(Prop::bind(move || SharedString::from(if props.private.get() { copy::GH_PRIVATE() } else { copy::GH_PUBLIC() })))
                        )
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            presence_avatars().label(copy::GH_HERE()).names(props.members).statuses(props.statuses).labels(split(copy::GH_WORDS())).max(5u32).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { GroupHeaderVariant::Stack => PresenceAvatarsVariant::Stack, GroupHeaderVariant::Roster => PresenceAvatarsVariant::Roster }))
                        )
                        .child(
                            caption().text(Prop::bind(move || SharedString::from(copy::GH_TOTAL().replace("{n}", &props.total.get().to_string())))).variant(CaptionVariant::Note)
                        )
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            toggle_button().pressed(joined).variant(ToggleButtonVariant::Ink)
                                .label(Prop::bind(move || SharedString::from(if joined.get() { copy::GH_JOINED() } else { copy::GH_JOIN() })))
                                .on_change(move |v: &bool| { joined.set(*v); cx.emit(GroupHeaderEvent::Join(*v)) })
                        )
                        .child(
                            button().label(copy::GH_INVITE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(GroupHeaderEvent::Invite))
                        )
                )
        })
    })
}
