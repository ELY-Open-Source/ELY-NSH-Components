//! 1901 GroupMembers: a group's members by role: admins, moderators and members as sections whose heads pin while their rows pass under. (compose 514165b9)

use ely_nsh_base::{CaptionVariant, StackVariant, StickyHeaderVariant, caption, stack, sticky_header};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GroupMembers`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GroupMembersProps {
    /// The members.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each member's role: 0 admin, 1 moderator, 2 member.
    #[prop(default)]
    pub roles: Prop<Vec<u32>>,
    /// Banded or ruled heads.
    #[prop(default)]
    pub variant: Prop<GroupMembersVariant>,
}

/// The looks of [`GroupMembers`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GroupMembersVariant {
    /// Banded heads.
    #[default]
    Band,
    /// Ruled heads.
    Rule,
}

/// What a [`GroupMembers`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GroupMembersEvent {
    /// A member was opened.
    #[args(member)]
    Select(u32),
}

/// a group's members by role: admins, moderators and members as sections whose heads pin while their rows pass under.
#[component]
pub fn GroupMembers(props: GroupMembersProps, cx: Scope<GroupMembersEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let order = move || props.names.with(|n| { let mut ix: Vec<u32> = (0..n.len() as u32).collect(); ix.sort_by_key(|i| props.roles.with(|r| r.get(*i as usize).copied().unwrap_or(2).min(2))); ix });
            stack().variant(StackVariant::Column)
                .child(
                    sticky_header().label(copy::GM_LABEL()).sections(split(copy::GM_ROLES()))
                        .counts(Prop::bind(move || (0..3u32).map(|k| props.roles.with(|r| (0..props.names.with(|n| n.len())).filter(|i| r.get(*i).copied().unwrap_or(2).min(2) == k).count() as u32)).collect::<Vec<_>>()))
                        .rows(Prop::bind(move || order().into_iter().map(|i| props.names.with(|n| n[i as usize].clone())).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { GroupMembersVariant::Band => StickyHeaderVariant::Band, GroupMembersVariant::Rule => StickyHeaderVariant::Rule }))
                        .on_select(move |k: &u32| if let Some(i) = order().get(*k as usize) { cx.emit(GroupMembersEvent::Select(*i)) })
                )
                .child(
                    caption().text(Prop::bind(move || SharedString::from(copy::GM_TOTAL().replace("{n}", &props.names.with(|n| n.len()).to_string())))).variant(CaptionVariant::Note)
                )
        })
    })
}
