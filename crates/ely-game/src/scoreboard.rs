//! 2086 Scoreboard: the match table: both teams' scores up top, then every player's kills, deaths, assists and score, sorted by a column, the player's row picked out. (compose d6285785)

use ely_nsh_base::{DataTableVariant, Size, StackVariant, data_table, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`Scoreboard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScoreboardProps {
    /// The two teams.
    #[prop(default)]
    pub teams: Prop<Vec<SharedString>>,
    /// Each team's score.
    #[prop(default)]
    pub scores: Prop<Vec<u32>>,
    /// Each player: name, team, kills, deaths, assists, score.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Striped or ledger rows.
    #[prop(default)]
    pub variant: Prop<ScoreboardVariant>,
}

/// The looks of [`Scoreboard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScoreboardVariant {
    /// Striped.
    #[default]
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`Scoreboard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScoreboardEvent {
    /// A player was picked.
    #[args(row)]
    Pick(u32),
}

/// the match table: both teams' scores up top, then every player's kills, deaths, assists and score, sorted by a column, the player's row picked out.
#[component]
pub fn Scoreboard(props: ScoreboardProps, cx: Scope<ScoreboardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let side = move |i: usize| props.teams.with(|t| t.get(i).cloned().unwrap_or_default());
            let pts = move |i: usize| props.scores.with(|s| s.get(i).copied().unwrap_or(0));
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::SB_TITLE()).items(Prop::bind(move || vec![side(0), side(1)])).values(Prop::bind(move || vec![SharedString::from(pts(0).to_string()), SharedString::from(pts(1).to_string())]))
                )
                .child(
                    data_table().label(copy::SB_TITLE()).columns(split(copy::SB_COLUMNS())).rows(props.rows).empty(copy::SB_EMPTY()).sort(copy::SB_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ScoreboardVariant::Striped => DataTableVariant::Striped, ScoreboardVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(ScoreboardEvent::Pick(*i)))
                )
        })
    })
}
