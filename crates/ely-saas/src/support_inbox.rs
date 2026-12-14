//! 1145 SupportInbox: the tickets waiting on the team: queues by status with counts, and the queue's tickets as conversations with requester and priority, urgent ones pinned. (compose 3f0af7ff)

use ely_nsh_base::{ConversationListVariant, Size, StackVariant, conversation_list, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SupportInbox`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SupportInboxProps {
    /// The tickets' subjects.
    #[prop(default)]
    pub subjects: Prop<Vec<SharedString>>,
    /// Who asked.
    #[prop(default)]
    pub requesters: Prop<Vec<SharedString>>,
    /// When each last changed.
    #[prop(default)]
    pub updated: Prop<Vec<SharedString>>,
    /// Each ticket's status: 0 open, 1 pending, 2 solved.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// Each ticket's priority: 0 low, 1 normal, 2 high, 3 urgent.
    #[prop(default)]
    pub priorities: Prop<Vec<u32>>,
    /// Roomy or dense rows.
    #[prop(default)]
    pub variant: Prop<SupportInboxVariant>,
}

/// The looks of [`SupportInbox`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SupportInboxVariant {
    /// Roomy rows.
    #[default]
    Rows,
    /// Dense rows.
    Dense,
}

/// What a [`SupportInbox`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SupportInboxEvent {
    /// A ticket was opened.
    #[args(ticket)]
    Open(u32),
}

/// the tickets waiting on the team: queues by status with counts, and the queue's tickets as conversations with requester and priority, urgent ones pinned.
#[component]
pub fn SupportInbox(props: SupportInboxProps, cx: Scope<SupportInboxEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let queue = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let keep = move || props.statuses.with(|st| st.iter().enumerate().filter(|(_, x)| **x == queue.get()).map(|(i, _)| i).collect::<Vec<_>>());
            let pick = move |v: &Vec<SharedString>| keep().into_iter().map(|i| v.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>();
            let level = move |i: usize| props.priorities.with(|p| p.get(i).copied().unwrap_or(1));
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::SX_QUEUES()).items(split(copy::SX_QUEUE_NAMES())).current(Prop::bind(move || queue.get())).size(Size::Small).on_change(move |i: &u32| queue.set(*i))
                        .counts(Prop::bind(move || props.statuses.with(|s| (0..3u32).map(|q| SharedString::from(s.iter().filter(|x| **x == q).count().to_string())).collect::<Vec<_>>())))
                )
                .child(
                    conversation_list().label(copy::SX_LABEL()).labels(split(copy::SX_WORDS()))
                        .names(Prop::bind(move || props.subjects.with(pick))).times(Prop::bind(move || props.updated.with(pick)))
                        .previews(Prop::bind(move || props.requesters.with(|r| keep().into_iter().map(|i| SharedString::from(format!("{} · {}", r.get(i).cloned().unwrap_or_default(), ely_nsh_base::copy::parts(copy::SX_PRIORITIES()).into_iter().nth(level(i) as usize).unwrap_or_default()))).collect::<Vec<_>>())))
                        .unread(Prop::bind(move || keep().into_iter().map(|i| u32::from(level(i) >= 2)).collect::<Vec<_>>()))
                        .marks(Prop::bind(move || keep().into_iter().map(|i| u32::from(level(i) == 3)).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { SupportInboxVariant::Rows => ConversationListVariant::Rows, SupportInboxVariant::Dense => ConversationListVariant::Dense }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(SupportInboxEvent::Open(*at as u32)) } })
                )
        })
    })
}
