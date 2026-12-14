//! 1784 GroupRide: riding with friends on one account: who is riding and their state, keys to add a rider or unlock all, and the limit on riders. (compose f117ead0)

use ely_nsh_base::{ButtonGroupVariant, PresenceAvatarsVariant, StackVariant, TextVariant, button_group, presence_avatars, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GroupRide`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GroupRideProps {
    /// The riders.
    #[prop(default)]
    pub riders: Prop<Vec<SharedString>>,
    /// Each rider's state: 0 riding, 1 paused, 2 waiting, 3 done.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// A stack or a roster.
    #[prop(default)]
    pub variant: Prop<GroupRideVariant>,
}

/// The looks of [`GroupRide`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GroupRideVariant {
    /// A stack.
    #[default]
    Stack,
    /// A roster.
    Roster,
}

/// What a [`GroupRide`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GroupRideEvent {
    /// 0 add rider, 1 unlock all.
    #[args(key)]
    Action(u32),
}

/// riding with friends on one account: who is riding and their state, keys to add a rider or unlock all, and the limit on riders.
#[component]
pub fn GroupRide(props: GroupRideProps, cx: Scope<GroupRideEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    presence_avatars().label(copy::GR_RIDERS()).names(props.riders).statuses(props.statuses).labels(split(copy::GR_WORDS())).max(5u32)
                        .variant(Prop::bind(move || match props.variant.get() { GroupRideVariant::Stack => PresenceAvatarsVariant::Stack, GroupRideVariant::Roster => PresenceAvatarsVariant::Roster }))
                )
                .child(
                    button_group().label(copy::GR_ACTIONS()).items(split(copy::GR_KEYS())).variant(ButtonGroupVariant::Outline).on_press(move |i: &u32| cx.emit(GroupRideEvent::Action(*i)))
                )
                .child(
                    text().text(copy::GR_LIMIT()).variant(TextVariant::Muted)
                )
        })
    })
}
