//! 2066 ContributorManager: the writers and their rights: each with avatar, role, stories this month and whether they are active, a role to change, and a key to invite one. (compose 91068e5b)

use ely_nsh_base::{AvatarVariant, ButtonVariant, CaptionVariant, HeadingVariant, SelectItem, Size, StackVariant, StatusDotVariant, TextVariant, avatar, button, caption, heading, select, stack, status_dot, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ContributorManager`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ContributorManagerProps {
    /// The contributors.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each one's role.
    #[prop(default)]
    pub roles: Prop<Vec<u32>>,
    /// Each one's stories this month.
    #[prop(default)]
    pub stories: Prop<Vec<u32>>,
    /// The contributors who are active.
    #[prop(default)]
    pub active: Prop<Vec<u32>>,
    /// Square or round avatars.
    #[prop(default)]
    pub variant: Prop<ContributorManagerVariant>,
}

/// The looks of [`ContributorManager`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ContributorManagerVariant {
    /// Square avatars.
    #[default]
    Square,
    /// Round avatars.
    Round,
}

/// What a [`ContributorManager`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContributorManagerEvent {
    /// A role changed.
    #[args(contributor, role)]
    Role(u32, u32),
    /// An invite was asked for.
    Invite,
}

/// the writers and their rights: each with avatar, role, stories this month and whether they are active, a role to change, and a key to invite one.
#[component]
pub fn ContributorManager(props: ContributorManagerProps, cx: Scope<ContributorManagerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = dynamic(move || { let look = match props.variant.get() { ContributorManagerVariant::Square => AvatarVariant::Square, ContributorManagerVariant::Round => AvatarVariant::Round };
              stack().variant(StackVariant::Column).children(props.names.get().into_iter().enumerate().map(move |(i, n)| { let on = props.active.with(|a| a.contains(&(i as u32)));
                stack().variant(StackVariant::Row)
                  .child(avatar().name(n.clone()).variant(look).size(Size::Small))
                  .child(stack().variant(StackVariant::Column).child(text().text(n).variant(TextVariant::Body))
                    .child(caption().text(SharedString::from(copy::CO_STORIES().replace("{n}", &props.stories.with(|s| s.get(i).copied().unwrap_or(0)).to_string()))).variant(CaptionVariant::Note)))
                  .child(status_dot().label(if on { copy::CO_ACTIVE() } else { copy::CO_AWAY() }).variant(if on { StatusDotVariant::Online } else { StatusDotVariant::Offline }).size(Size::Small))
                  .child(select().label(copy::CO_ROLE()).placeholder(copy::CO_ROLE()).clear("").size(Size::Small)
                    .items(split(copy::CO_ROLES()).into_iter().enumerate().map(|(r, n)| SelectItem::new(r.to_string(), n)).collect::<Vec<_>>())
                    .value(Some(SharedString::from(props.roles.with(|r| r.get(i).copied().unwrap_or(0)).to_string())))
                    .on_change(move |v: &String| cx.emit(ContributorManagerEvent::Role(i as u32, v.parse().unwrap_or(0))))) })).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::CO_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            button().label(copy::CO_INVITE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(ContributorManagerEvent::Invite))
                        )
                )
                .child(
                    rows
                )
        })
    })
}
