//! 1885 ProfileTabs: the sections of a profile as tabs, each with its count, the current one marked, and the arrow keys stepping them. (compose 514165b9)

use ely_nsh_base::{DividerVariant, StackVariant, TabVariant, divider, stack, tab};
use nsh_core::prelude::*;

/// The props of [`ProfileTabs`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProfileTabsProps {
    /// The sections.
    #[prop(default)]
    pub tabs: Prop<Vec<SharedString>>,
    /// Each section's count.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// The section shown.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Underlined, folder or block tabs.
    #[prop(default)]
    pub variant: Prop<ProfileTabsVariant>,
}

/// The looks of [`ProfileTabs`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProfileTabsVariant {
    /// Underlined tabs.
    #[default]
    Underline,
    /// Folder tabs.
    Folder,
    /// Block tabs.
    Block,
}

/// What a [`ProfileTabs`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProfileTabsEvent {
    /// Another section was chosen.
    #[args(tab)]
    Change(u32),
}

/// the sections of a profile as tabs, each with its count, the current one marked, and the arrow keys stepping them.
#[component]
pub fn ProfileTabs(props: ProfileTabsProps, cx: Scope<ProfileTabsEvent>) -> impl IntoElement {
    let at = signal(props.current.get_untracked());
    effect(move || at.set(props.current.get()));
    let row = dynamic(move || stack().variant(StackVariant::Row).children(props.tabs.get().into_iter().enumerate().map(move |(i, t)| { let i = i as u32;
      tab().label(SharedString::from(format!("{t} {}", props.counts.with(|c| c.get(i as usize).copied().unwrap_or(0))))).selected(at.get() == i)
        .variant(match props.variant.get() { ProfileTabsVariant::Underline => TabVariant::Underline, ProfileTabsVariant::Folder => TabVariant::Folder, ProfileTabsVariant::Block => TabVariant::Block })
        .on_press(move || { at.set(i); cx.emit(ProfileTabsEvent::Change(i)) }) })).into_element());
    stack().variant(StackVariant::Column)
        .child(
            row
        )
        .child(
            divider().variant(DividerVariant::Heavy)
        )
}
