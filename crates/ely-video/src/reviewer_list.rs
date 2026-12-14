//! 1472 ReviewerList: who reviews the cut: their faces with whether they are watching now, and a key to invite another. (compose dd463052)

use ely_nsh_base::{ButtonVariant, PresenceAvatarsVariant, Size, StackVariant, button, presence_avatars, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReviewerList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReviewerListProps {
    /// The reviewers.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each one: 0 watching, 1 away, 2 busy, 3 not in.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// A stack or roster.
    #[prop(default)]
    pub variant: Prop<ReviewerListVariant>,
}

/// The looks of [`ReviewerList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReviewerListVariant {
    /// A stack of faces.
    #[default]
    Stack,
    /// A roster.
    Roster,
}

/// What a [`ReviewerList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReviewerListEvent {
    /// A reviewer was picked.
    #[args(reviewer)]
    Select(u32),
    /// Invite was pressed.
    Invite,
}

/// who reviews the cut: their faces with whether they are watching now, and a key to invite another.
#[component]
pub fn ReviewerList(props: ReviewerListProps, cx: Scope<ReviewerListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    presence_avatars().label(copy::RL_LABEL()).names(props.names).statuses(props.statuses).labels(split(copy::RL_WORDS())).max(5)
                        .variant(Prop::bind(move || match props.variant.get() { ReviewerListVariant::Stack => PresenceAvatarsVariant::Stack, ReviewerListVariant::Roster => PresenceAvatarsVariant::Roster }))
                        .on_select(move |i: &u32| cx.emit(ReviewerListEvent::Select(*i)))
                )
                .child(
                    button().label(copy::RL_INVITE()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(ReviewerListEvent::Invite))
                )
        })
    })
}
