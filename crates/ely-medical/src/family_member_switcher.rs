//! 0819 FamilyMemberSwitcher: whose records are open: the family members on the account with how each is related, the one in view marked, and their faces in a row. (compose 7c58d73b)

use ely_nsh_base::{AppSwitcherVariant, AvatarGroupVariant, Size, StackVariant, app_switcher, avatar_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FamilyMemberSwitcher`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FamilyMemberSwitcherProps {
    /// The family members.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// How each is related.
    #[prop(default)]
    pub relations: Prop<Vec<SharedString>>,
    /// The member in view.
    #[prop(default)]
    pub current: Prop<u32>,
    /// A grid or strip.
    #[prop(default)]
    pub variant: Prop<FamilyMemberSwitcherVariant>,
}

/// The looks of [`FamilyMemberSwitcher`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FamilyMemberSwitcherVariant {
    /// A grid.
    #[default]
    Grid,
    /// A strip.
    Strip,
}

/// What a [`FamilyMemberSwitcher`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FamilyMemberSwitcherEvent {
    /// Another member was chosen.
    #[args(member)]
    Switch(u32),
}

/// whose records are open: the family members on the account with how each is related, the one in view marked, and their faces in a row.
#[component]
pub fn FamilyMemberSwitcher(props: FamilyMemberSwitcherProps, cx: Scope<FamilyMemberSwitcherEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            effect(move || at.set(props.current.get()));
            stack().variant(StackVariant::Column)
                .child(
                    avatar_group().names(props.names).label(copy::FM_FACES()).max(5).overflow(copy::FM_MORE()).more(copy::FM_MORE_LABEL()).variant(AvatarGroupVariant::Row).size(Size::Small)
                )
                .child(
                    app_switcher().label(copy::FM_LABEL()).apps(props.names).descriptions(props.relations).current(Prop::bind(move || at.get())).open(copy::FM_OPEN())
                        .variant(Prop::bind(move || match props.variant.get() { FamilyMemberSwitcherVariant::Grid => AppSwitcherVariant::Grid, FamilyMemberSwitcherVariant::Strip => AppSwitcherVariant::Strip }))
                        .on_switch(move |i: &u32| { at.set(*i); cx.emit(FamilyMemberSwitcherEvent::Switch(*i)) })
                )
        })
    })
}
