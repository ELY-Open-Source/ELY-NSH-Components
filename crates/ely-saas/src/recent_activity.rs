//! 1070 RecentActivity: what happened lately in an account: who did what and when, filtered by kind, with a link to the full log. (compose ffc44666)

use ely_nsh_base::{ActivityLogVariant, StackVariant, activity_log, link, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RecentActivity`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RecentActivityProps {
    /// Who did each thing.
    #[prop(default)]
    pub actors: Prop<Vec<SharedString>>,
    /// What each did.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// Each entry's kind: 0 change, 1 access, 2 billing.
    #[prop(default)]
    pub kinds: Prop<Vec<u32>>,
    /// When each happened.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A ledger or plain lines.
    #[prop(default)]
    pub variant: Prop<RecentActivityVariant>,
}

/// The looks of [`RecentActivity`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RecentActivityVariant {
    /// A ledger.
    #[default]
    Ledger,
    /// Plain lines.
    Lines,
}

/// What a [`RecentActivity`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RecentActivityEvent {
    /// Older entries were asked for.
    Earlier,
    /// The full log was asked for.
    All,
}

/// what happened lately in an account: who did what and when, filtered by kind, with a link to the full log.
#[component]
pub fn RecentActivity(props: RecentActivityProps, cx: Scope<RecentActivityEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let words = move || props.kinds.with(|k| k.iter().map(|i| SharedString::from(ely_nsh_base::copy::parts(copy::RA_WORDS()).into_iter().nth(*i as usize + 1).unwrap_or_default())).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    activity_log().label(copy::RA_TITLE()).actors(props.actors).actions(props.actions).kinds(Prop::bind(words)).times(props.times).labels(split(copy::RA_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { RecentActivityVariant::Ledger => ActivityLogVariant::Ledger, RecentActivityVariant::Lines => ActivityLogVariant::Lines }))
                        .on_earlier(move || cx.emit(RecentActivityEvent::Earlier))
                )
                .child(
                    link().text(copy::RA_ALL()).on_press(move || cx.emit(RecentActivityEvent::All))
                )
        })
    })
}
