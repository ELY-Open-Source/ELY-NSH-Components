//! 1232 IndexAdvisor: indexes worth adding: how many suggestions and the time they would save, and a card per suggestion with the table and columns, why, the gain, the statement, and a key to create it. (compose 849b3d11)

use ely_nsh_base::{CardVariant, CodeVariant, StackVariant, card, code, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IndexAdvisor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IndexAdvisorProps {
    /// Each suggestion's table and columns.
    #[prop(default)]
    pub targets: Prop<Vec<SharedString>>,
    /// Why each helps.
    #[prop(default)]
    pub reasons: Prop<Vec<SharedString>>,
    /// Each one's saving in percent of query time.
    #[prop(default)]
    pub gains: Prop<Vec<f64>>,
    /// Each one's CREATE INDEX statement.
    #[prop(default)]
    pub statements: Prop<Vec<SharedString>>,
    /// Outline or rail cards.
    #[prop(default)]
    pub variant: Prop<IndexAdvisorVariant>,
}

/// The looks of [`IndexAdvisor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IndexAdvisorVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Railed.
    Rail,
}

/// What a [`IndexAdvisor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IndexAdvisorEvent {
    /// An index was created from a suggestion.
    #[args(suggestion)]
    Create(u32),
}

/// indexes worth adding: how many suggestions and the time they would save, and a card per suggestion with the table and columns, why, the gain, the statement, and a key to create it.
#[component]
pub fn IndexAdvisor(props: IndexAdvisorProps, cx: Scope<IndexAdvisorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let cards = dynamic(move || stack().variant(StackVariant::Column).children(props.targets.get().into_iter().enumerate().map(move |(i, t)| card().title(t).action(copy::IA_CREATE())
                .body(props.reasons.with(|r| r.get(i).cloned().unwrap_or_default()))
                .meta(SharedString::from(copy::IA_GAIN().replace("{n}", &format!("{:.0}", props.gains.with(|g| g.get(i).copied().unwrap_or(0.0))))))
                .variant(match props.variant.get() { IndexAdvisorVariant::Outline => CardVariant::Outline, IndexAdvisorVariant::Rail => CardVariant::Rail })
                .on_action(move || cx.emit(IndexAdvisorEvent::Create(i as u32)))
                .child(code().text(props.statements.with(|s| s.get(i).cloned().unwrap_or_default())).variant(CodeVariant::Ink)))).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::IA_STATS()).items(split(copy::IA_STAT_NAMES()))
                        .values(Prop::bind(move || vec![SharedString::from(props.targets.with(|t| t.len()).to_string()), SharedString::from(copy::IA_GAIN().replace("{n}", &format!("{:.0}", props.gains.with(|g| g.iter().copied().fold(0.0, f64::max)))))]))
                )
                .child(
                    cards
                )
        })
    })
}
