//! 1534 PresenceIndicator: who is home: each person's face with a home or away dot, and a tag with how many are in. (compose 7fde77d6)

use ely_nsh_base::{BadgeVariant, PresenceAvatarsVariant, Size, StackVariant, badge, presence_avatars, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PresenceIndicator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PresenceIndicatorProps {
    /// The people.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Where each is: 0 home, 1 nearby, 2 busy, 3 away.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// A stack or roster.
    #[prop(default)]
    pub variant: Prop<PresenceIndicatorVariant>,
}

/// The looks of [`PresenceIndicator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PresenceIndicatorVariant {
    /// A stack.
    #[default]
    Stack,
    /// A roster.
    Roster,
}

/// What a [`PresenceIndicator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PresenceIndicatorEvent {
    /// A person was picked.
    #[args(index)]
    Select(u32),
}

/// who is home: each person's face with a home or away dot, and a tag with how many are in.
#[component]
pub fn PresenceIndicator(props: PresenceIndicatorProps, cx: Scope<PresenceIndicatorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let home = move || SharedString::from(copy::PI_HOME().replace("{n}", &props.statuses.with(|s| s.iter().filter(|v| **v == 0).count()).to_string()));
            stack().variant(StackVariant::Row)
                .child(
                    presence_avatars().label(copy::PI_LABEL()).names(props.names).statuses(props.statuses).labels(split(copy::PI_WORDS())).max(6)
                        .variant(Prop::bind(move || match props.variant.get() { PresenceIndicatorVariant::Stack => PresenceAvatarsVariant::Stack, PresenceIndicatorVariant::Roster => PresenceAvatarsVariant::Roster }))
                        .on_select(move |i: &u32| cx.emit(PresenceIndicatorEvent::Select(*i)))
                )
                .child(
                    badge().label(Prop::bind(home)).announce(Prop::bind(home)).variant(BadgeVariant::Accent).size(Size::Small)
                )
        })
    })
}
