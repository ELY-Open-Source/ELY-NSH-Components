//! 1533 FamilyMembers: the people in the home: their faces in a row, each with a role, and a key to invite someone. (compose 7fde77d6)

use ely_nsh_base::{ButtonVariant, ListVariant, Size, StackVariant, avatar_group, button, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FamilyMembers`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FamilyMembersProps {
    /// The people.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each person's role.
    #[prop(default)]
    pub roles: Prop<Vec<SharedString>>,
    /// Rows or indexed list.
    #[prop(default)]
    pub variant: Prop<FamilyMembersVariant>,
}

/// The looks of [`FamilyMembers`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FamilyMembersVariant {
    /// Rows.
    #[default]
    Rows,
    /// An indexed list.
    Index,
}

/// What a [`FamilyMembers`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FamilyMembersEvent {
    /// A person was picked.
    #[args(index)]
    Select(u32),
    /// Invite was pressed.
    Invite,
}

/// the people in the home: their faces in a row, each with a role, and a key to invite someone.
#[component]
pub fn FamilyMembers(props: FamilyMembersProps, cx: Scope<FamilyMembersEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    avatar_group().names(props.names).label(copy::FM_LABEL()).max(5).overflow(copy::FM_OVERFLOW()).more(copy::FM_MORE()).size(Size::Small)
                )
                .child(
                    list().label(copy::FM_LABEL()).items(props.names).descriptions(props.roles).empty(copy::FM_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { FamilyMembersVariant::Rows => ListVariant::Rows, FamilyMembersVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| cx.emit(FamilyMembersEvent::Select(*i)))
                )
                .child(
                    button().label(copy::FM_INVITE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(FamilyMembersEvent::Invite))
                )
        })
    })
}
