//! 1720 DriverProfiles: who is driving: the profile in use with its seat, mirrors and drives, and a menu to switch to another. (compose eaaaed5c)

use ely_nsh_base::{StackVariant, UserCardVariant, dropdown_menu, stack, user_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DriverProfiles`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DriverProfilesProps {
    /// The profiles.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The profile in use.
    #[prop(default)]
    pub current: Prop<u32>,
    /// The profile's seat slot, mirror slot and drives, as shown.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// A card or hover card.
    #[prop(default)]
    pub variant: Prop<DriverProfilesVariant>,
}

/// The looks of [`DriverProfiles`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DriverProfilesVariant {
    /// A card.
    #[default]
    Card,
    /// A hover card.
    Hover,
}

/// What a [`DriverProfiles`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DriverProfilesEvent {
    /// Another profile was chosen.
    #[args(profile)]
    Switch(u32),
}

/// who is driving: the profile in use with its seat, mirrors and drives, and a menu to switch to another.
#[component]
pub fn DriverProfiles(props: DriverProfilesProps, cx: Scope<DriverProfilesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    user_card().name(Prop::bind(move || props.names.with(|n| n.get(props.current.get() as usize).cloned().unwrap_or_default()))).bio(copy::DP_BIO()).stats(split(copy::DP_STATS())).values(props.values).labels(split(copy::DP_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { DriverProfilesVariant::Card => UserCardVariant::Card, DriverProfilesVariant::Hover => UserCardVariant::Hover }))
                )
                .child(
                    dropdown_menu().label(copy::DP_SWITCH()).trigger(copy::DP_SWITCH()).items(props.names).value(props.current).checked(copy::DP_CHECKED())
                        .on_change(move |i: &u32| cx.emit(DriverProfilesEvent::Switch(*i)))
                )
        })
    })
}
