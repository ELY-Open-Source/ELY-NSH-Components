//! 0422 AnalystRatingBar: analyst ratings as one stacked bar from strong buy to sell, the consensus on a badge and the count beside. (compose b5d59089)

use ely_nsh_base::{BadgeVariant, BarChartVariant, StackVariant, TextVariant, badge, bar_chart, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AnalystRatingBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AnalystRatingBarProps {
    /// Strong buy, buy, hold, sell and strong sell.
    #[prop(default)]
    pub counts: Prop<Vec<f64>>,
    /// Stacked or grouped.
    #[prop(default)]
    pub variant: Prop<AnalystRatingBarVariant>,
}

/// The looks of [`AnalystRatingBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AnalystRatingBarVariant {
    /// One stacked bar.
    #[default]
    Stacked,
    /// Bars side by side.
    Grouped,
}

/// analyst ratings as one stacked bar from strong buy to sell, the consensus on a badge and the count beside.
#[component]
pub fn AnalystRatingBar(props: AnalystRatingBarProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let score = move || props.counts.with(|c| { let n: f64 = c.iter().sum(); if n > 0.0 { c.iter().enumerate().map(|(i, v)| i as f64 * v).sum::<f64>() / n } else { 2.0 } });
            let consensus = move || ely_nsh_base::copy::parts(copy::AR_CONSENSUS()).into_iter().nth(score().round() as usize).unwrap_or_default().to_owned();
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(consensus()))).variant(BadgeVariant::Accent)
                        )
                        .child(
                            text().text(Prop::bind(move || SharedString::from(copy::AR_COUNT().replace("{n}", &props.counts.with(|c| c.iter().sum::<f64>()).to_string())))).variant(TextVariant::Muted)
                        )
                )
                .child(
                    bar_chart().label(copy::AR_TITLE()).series(split(copy::AR_RATINGS())).categories(vec![SharedString::from(copy::AR_TITLE())]).unit(copy::AR_UNIT())
                        .values(Prop::bind(move || vec![props.counts.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { AnalystRatingBarVariant::Stacked => BarChartVariant::Stacked, AnalystRatingBarVariant::Grouped => BarChartVariant::Grouped }))
                )
        })
    })
}
