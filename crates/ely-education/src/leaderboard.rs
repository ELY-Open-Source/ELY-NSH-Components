//! 1030 Leaderboard: who earned the most points: a switch between this week, this month and all time, the ranks with names and points, and the learner's own rank shown even when off the list. (compose 06b0671c)

use ely_nsh_base::{BadgeVariant, ListVariant, Size, StackVariant, badge, list, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`Leaderboard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LeaderboardProps {
    /// The ranked names for week, month and all time.
    #[prop(default)]
    pub names: Prop<Vec<Vec<SharedString>>>,
    /// Their points, matching.
    #[prop(default)]
    pub points: Prop<Vec<Vec<SharedString>>>,
    /// The learner's own rank and points for each period.
    #[prop(default)]
    pub mine: Prop<Vec<SharedString>>,
    /// Numbered or rows.
    #[prop(default)]
    pub variant: Prop<LeaderboardVariant>,
}

/// The looks of [`Leaderboard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LeaderboardVariant {
    /// Numbered.
    #[default]
    Index,
    /// Rows.
    Rows,
}

/// What a [`Leaderboard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LeaderboardEvent {
    /// Another period was shown.
    #[args(period)]
    Period(u32),
    /// A learner was opened.
    #[args(rank)]
    Open(u32),
}

/// who earned the most points: a switch between this week, this month and all time, the ranks with names and points, and the learner's own rank shown even when off the list.
#[component]
pub fn Leaderboard(props: LeaderboardProps, cx: Scope<LeaderboardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let period = signal(0u32);
            let pick = move |v: &Vec<Vec<SharedString>>| v.get(period.get() as usize).cloned().unwrap_or_default();
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::LB_PERIOD()).items(split(copy::LB_PERIODS())).value(Prop::bind(move || period.get())).size(Size::Small)
                        .on_change(move |i: &u32| { period.set(*i); cx.emit(LeaderboardEvent::Period(*i)) })
                )
                .child(
                    list().label(copy::LB_LABEL()).empty(copy::LB_EMPTY())
                        .items(Prop::bind(move || props.names.with(pick))).descriptions(Prop::bind(move || props.points.with(pick)))
                        .variant(Prop::bind(move || match props.variant.get() { LeaderboardVariant::Index => ListVariant::Index, LeaderboardVariant::Rows => ListVariant::Rows }))
                        .on_select(move |i: &u32| cx.emit(LeaderboardEvent::Open(*i)))
                )
                .child(
                    badge().label(Prop::bind(move || props.mine.with(|m| m.get(period.get() as usize).cloned().unwrap_or_default()))).announce(copy::LB_YOU()).variant(BadgeVariant::Accent)
                )
        })
    })
}
