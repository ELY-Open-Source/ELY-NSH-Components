//! 1899 BlockedUsers: the people you have blocked, each with an unblock key that asks first, and an empty plate when there are none. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, EmptyStateVariant, InlineConfirmVariant, PanelVariant, Size, StackVariant, avatar, empty_state, inline_confirm, label, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BlockedUsers`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BlockedUsersProps {
    /// The people blocked.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// When each was blocked.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// Danger or plain unblock keys.
    #[prop(default)]
    pub variant: Prop<BlockedUsersVariant>,
}

/// The looks of [`BlockedUsers`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BlockedUsersVariant {
    /// Danger keys.
    #[default]
    Danger,
    /// Plain keys.
    Plain,
}

/// What a [`BlockedUsers`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BlockedUsersEvent {
    /// A person was unblocked.
    #[args(person)]
    Unblock(u32),
}

/// the people you have blocked, each with an unblock key that asks first, and an empty plate when there are none.
#[component]
pub fn BlockedUsers(props: BlockedUsersProps, cx: Scope<BlockedUsersEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rows = dynamic(move || if props.names.with(|n| n.is_empty()) { empty_state().title(copy::BU_EMPTY()).body(copy::BU_EMPTY_BODY()).variant(EmptyStateVariant::Inline).into_element() } else {
              stack().variant(StackVariant::Column).children(props.names.get().into_iter().enumerate().map(move |(i, n)| { let i = i as u32;
                stack().variant(StackVariant::Row)
                  .child(avatar().name(n.clone()).variant(AvatarVariant::Ink).size(Size::Small))
                  .child(label().text(n.clone()).note(props.dates.with(|d| d.get(i as usize).cloned().unwrap_or_default())))
                  .child(inline_confirm().action(copy::BU_UNBLOCK()).prompt(SharedString::from(copy::BU_ASK().replace("{name}", &n))).confirm(copy::BU_CONFIRM()).cancel(copy::BU_CANCEL()).done(copy::BU_DONE()).size(Size::Small)
                    .variant(match props.variant.get() { BlockedUsersVariant::Danger => InlineConfirmVariant::Danger, BlockedUsersVariant::Plain => InlineConfirmVariant::Plain })
                    .on_confirm(move || cx.emit(BlockedUsersEvent::Unblock(i)))) })).into_element() });
            panel().title(copy::BU_TITLE()).variant(PanelVariant::Ruled)
                .meta(Prop::bind(move || SharedString::from(copy::BU_COUNT().replace("{n}", &props.names.with(|n| n.len()).to_string()))))
                .child(
                    rows
                )
        })
    })
}
