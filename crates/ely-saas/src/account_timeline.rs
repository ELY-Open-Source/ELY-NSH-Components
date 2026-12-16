//! 1154 AccountTimeline: everything that happened to one customer account, in order: the kinds of event to show picked as chips, the events on a rail with their details, and a count by kind. (compose ffc44666)

use ely_nsh_base::{KpiStripVariant, Size, StackVariant, TimelineVariant, chip_select, kpi_strip, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AccountTimeline`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AccountTimelineProps {
    /// The kinds of event.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// The events, newest first.
    #[prop(default)]
    pub events: Prop<Vec<SharedString>>,
    /// When each happened.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A line on each.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Each event's kind.
    #[prop(default)]
    pub members: Prop<Vec<u32>>,
    /// A rail or ledger.
    #[prop(default)]
    pub variant: Prop<AccountTimelineVariant>,
}

/// The looks of [`AccountTimeline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AccountTimelineVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`AccountTimeline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AccountTimelineEvent {
    /// An event was chosen.
    #[args(event)]
    Select(u32),
}

/// everything that happened to one customer account, in order: the kinds of event to show picked as chips, the events on a rail with their details, and a count by kind.
#[component]
pub fn AccountTimeline(props: AccountTimelineProps, cx: Scope<AccountTimelineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let shown = signal(None::<Vec<String>>);
            let on = move || shown.get().unwrap_or_else(|| props.kinds.get().iter().map(|s| s.to_string()).collect());
            let keep = move || props.members.with(|m| props.kinds.with(|k| m.iter().enumerate().filter(|(_, x)| k.get(**x as usize).is_some_and(|n| on().iter().any(|s| s.as_str() == n.as_ref()))).map(|(i, _)| i).collect::<Vec<_>>()));
            let pick = move |v: &Vec<SharedString>| keep().into_iter().map(|i| v.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    chip_select().label(copy::AT_KINDS()).items(props.kinds).value(Prop::bind(move || on().into_iter().map(SharedString::from).collect::<Vec<_>>())).size(Size::Small).on_change(move |v: &Vec<String>| shown.set(Some(v.clone())))
                )
                .child(
                    kpi_strip().label(copy::AT_COUNTS()).items(props.kinds).variant(KpiStripVariant::Strip)
                        .values(Prop::bind(move || props.members.with(|m| props.kinds.with(|k| (0..k.len()).map(|i| SharedString::from(m.iter().filter(|x| **x as usize == i).count().to_string())).collect::<Vec<_>>()))))
                )
                .child(
                    timeline().label(copy::AT_LABEL()).now(copy::AT_NOW()).current(u32::MAX)
                        .events(Prop::bind(move || props.events.with(pick))).times(Prop::bind(move || props.times.with(pick))).details(Prop::bind(move || props.details.with(pick)))
                        .variant(Prop::bind(move || match props.variant.get() { AccountTimelineVariant::Rail => TimelineVariant::Rail, AccountTimelineVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(AccountTimelineEvent::Select(*at as u32)) } })
                )
        })
    })
}
