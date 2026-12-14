//! 2140 PostMatchSummary: after the match: won or lost with the final score, the player's numbers in a strip, their damage round by round, experience gained, and keys to play again or leave. (compose d6285785)

use ely_nsh_base::{BarChartVariant, ButtonVariant, HeadingVariant, LineChartVariant, StackVariant, bar_chart, button, heading, kpi_strip, line_chart, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PostMatchSummary`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PostMatchSummaryProps {
    /// Whether the player's side won.
    #[prop(default)]
    pub won: Prop<bool>,
    /// The final score.
    #[prop(default)]
    pub score: Prop<SharedString>,
    /// Kills, deaths, assists and damage.
    #[prop(default)]
    pub numbers: Prop<Vec<SharedString>>,
    /// The rounds.
    #[prop(default)]
    pub rounds: Prop<Vec<SharedString>>,
    /// Damage dealt in each round.
    #[prop(default)]
    pub damage: Prop<Vec<f64>>,
    /// Experience toward the next level, 0 to 100.
    #[prop(default)]
    pub xp: Prop<f64>,
    /// Bars or a line.
    #[prop(default)]
    pub variant: Prop<PostMatchSummaryVariant>,
}

/// The looks of [`PostMatchSummary`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PostMatchSummaryVariant {
    /// Bars.
    #[default]
    Bars,
    /// A line.
    Line,
}

/// What a [`PostMatchSummary`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PostMatchSummaryEvent {
    /// Play again was pressed.
    Again,
    /// Leave was pressed.
    Leave,
}

/// after the match: won or lost with the final score, the player's numbers in a strip, their damage round by round, experience gained, and keys to play again or leave.
#[component]
pub fn PostMatchSummary(props: PostMatchSummaryProps, cx: Scope<PostMatchSummaryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let chart = dynamic(move || match props.variant.get() {
              PostMatchSummaryVariant::Bars => bar_chart().label(copy::PS_DAMAGE()).series(vec![SharedString::from(copy::PS_DAMAGE())]).values(vec![props.damage.get()]).categories(props.rounds.get()).variant(BarChartVariant::Grouped).into_element(),
              PostMatchSummaryVariant::Line => line_chart().label(copy::PS_DAMAGE()).series(vec![SharedString::from(copy::PS_DAMAGE())]).values(vec![props.damage.get()]).ticks(props.rounds.get()).variant(LineChartVariant::Area).into_element(),
            });
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(Prop::bind(move || SharedString::from(if props.won.get() { copy::PS_WON() } else { copy::PS_LOST() }))).index(props.score).variant(HeadingVariant::Display)
                )
                .child(
                    kpi_strip().label(copy::PS_NUMBERS()).items(split(copy::PS_TERMS())).values(props.numbers)
                )
                .child(
                    chart
                )
                .child(
                    progress_bar().label(copy::PS_XP()).value(props.xp).format(copy::PS_PERCENT())
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::PS_LEAVE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(PostMatchSummaryEvent::Leave))
                        )
                        .child(
                            button().label(copy::PS_AGAIN()).variant(ButtonVariant::Primary).on_press(move || cx.emit(PostMatchSummaryEvent::Again))
                        )
                )
        })
    })
}
