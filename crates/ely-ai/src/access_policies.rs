//! 2630 AccessPolicies: who may do what: the roles as tabs with their member counts, the permissions to tick for the role picked, and a key to save. (compose 20975926)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, SegmentedNavVariant, Size, StackVariant, button, checkbox_group, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AccessPolicies`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AccessPoliciesProps {
    /// The roles.
    #[prop(default)]
    pub roles: Prop<Vec<SharedString>>,
    /// How many hold each role.
    #[prop(default)]
    pub members: Prop<Vec<SharedString>>,
    /// The permissions.
    #[prop(default)]
    pub permissions: Prop<Vec<SharedString>>,
    /// The permissions each role holds.
    #[prop(default)]
    pub granted: Prop<Vec<Vec<SharedString>>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<AccessPoliciesVariant>,
}

/// The looks of [`AccessPolicies`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AccessPoliciesVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`AccessPolicies`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AccessPoliciesEvent {
    /// A role's permissions were saved.
    #[args(role, permissions)]
    Save(u32, Vec<String>),
}

/// who may do what: the roles as tabs with their member counts, the permissions to tick for the role picked, and a key to save.
#[component]
pub fn AccessPolicies(props: AccessPoliciesProps, cx: Scope<AccessPoliciesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let role = signal(0u32);
            let picked = signal(Vec::<String>::new());
            effect(move || { let r = role.get() as usize; picked.set(props.granted.with(|g| g.get(r).map(|v| v.iter().map(|s| s.to_string()).collect()).unwrap_or_default())) });
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::AX_ROLES()).items(props.roles).counts(props.members).current(Prop::bind(move || role.get())).variant(SegmentedNavVariant::Strip).on_change(move |i: &u32| role.set(*i))
                )
                .child(
                    checkbox_group().label(copy::AX_PERMISSIONS()).items(props.permissions).on_change(move |v: &Vec<String>| picked.set(v.clone()))
                        .value(Prop::bind(move || picked.with(|p| p.iter().map(|s| SharedString::from(s.clone())).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { AccessPoliciesVariant::List => CheckboxGroupVariant::List, AccessPoliciesVariant::Card => CheckboxGroupVariant::Card }))
                )
                .child(
                    button().label(copy::AX_SAVE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(AccessPoliciesEvent::Save(role.get_untracked(), picked.get_untracked())))
                )
        })
    })
}
