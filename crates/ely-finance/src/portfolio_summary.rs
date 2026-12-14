//! 0399 PortfolioSummary: the portfolio's value with its day change and trend on a stat card, cash, invested and P&L in a strip beside. (compose b5d59089)

use ely_nsh_base::{StackVariant, StatCardVariant, kpi_strip, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PortfolioSummary`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PortfolioSummaryProps {
    /// Total value, as the caller writes it.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The day's change, signed.
    #[prop(default)]
    pub change: Prop<SharedString>,
    /// Value over the period.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// Cash, invested, unrealised and realised P&L.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Plate or ink card.
    #[prop(default)]
    pub variant: Prop<PortfolioSummaryVariant>,
}

/// The looks of [`PortfolioSummary`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PortfolioSummaryVariant {
    /// A plate card.
    #[default]
    Plate,
    /// An inverted card.
    Ink,
}

/// the portfolio's value with its day change and trend on a stat card, cash, invested and P&L in a strip beside.
#[component]
pub fn PortfolioSummary(props: PortfolioSummaryProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::PS_VALUE()).value(props.value).delta(props.change).up(copy::PS_UP()).down(copy::PS_DOWN()).period(copy::PS_PERIOD()).trend(props.trend)
                        .variant(Prop::bind(move || match props.variant.get() { PortfolioSummaryVariant::Plate => StatCardVariant::Plate, PortfolioSummaryVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    kpi_strip().label(copy::PS_FIGURES()).items(split(copy::PS_FIGURE_NAMES())).values(props.figures)
                )
        })
    })
}
