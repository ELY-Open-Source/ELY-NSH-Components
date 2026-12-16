//! 2624 UsageByTeam: who uses the tokens: each team's share in a pie or donut, and a table of teams with tokens and share. (compose 20975926)

use ely_nsh_base::{PieChartVariant, Size, StackVariant, data_table, pie_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`UsageByTeam`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct UsageByTeamProps {
    /// Each team.
    #[prop(default)]
    pub teams: Prop<Vec<SharedString>>,
    /// Each team's tokens, in millions.
    #[prop(default)]
    pub tokens: Prop<Vec<f64>>,
    /// A donut or a pie.
    #[prop(default)]
    pub variant: Prop<UsageByTeamVariant>,
}

/// The looks of [`UsageByTeam`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum UsageByTeamVariant {
    /// A donut.
    #[default]
    Donut,
    /// A pie.
    Pie,
}

/// What a [`UsageByTeam`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UsageByTeamEvent {
    /// A team was opened.
    #[args(team)]
    Open(u32),
}

/// who uses the tokens: each team's share in a pie or donut, and a table of teams with tokens and share.
#[component]
pub fn UsageByTeam(props: UsageByTeamProps, cx: Scope<UsageByTeamEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    pie_chart().label(copy::UT_TITLE()).slices(props.teams).values(props.tokens).unit(copy::UT_UNIT()).total(copy::UT_TOTAL())
                        .variant(Prop::bind(move || match props.variant.get() { UsageByTeamVariant::Donut => PieChartVariant::Donut, UsageByTeamVariant::Pie => PieChartVariant::Pie }))
                )
                .child(
                    data_table().label(copy::UT_TABLE()).columns(split(copy::UT_COLUMNS())).empty(copy::UT_EMPTY()).sort(copy::UT_SORT()).size(Size::Small)
                        .rows(Prop::bind(move || { let sum = props.tokens.with(|t| t.iter().sum::<f64>()).max(f64::MIN_POSITIVE); props.teams.with(|t| t.iter().enumerate().map(|(i, n)| { let v = props.tokens.with(|x| x.get(i).copied().unwrap_or(0.0));
                        vec![n.clone(), SharedString::from(format!("{v:.1}")), SharedString::from(format!("{:.0}%", v / sum * 100.0))] }).collect::<Vec<_>>()) }))
                        .on_select(move |i: &u32| cx.emit(UsageByTeamEvent::Open(*i)))
                )
        })
    })
}
