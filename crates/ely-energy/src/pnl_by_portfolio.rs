//! 2373 PnlByPortfolio: profit and loss by portfolio: the total, realized and unrealized by portfolio in bars, and each portfolio's figures to open. (compose df1b3680)

use ely_nsh_base::{BarChartVariant, NumberDisplayVariant, Size, StackVariant, bar_chart, data_table, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PnlByPortfolio`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PnlByPortfolioProps {
    /// Total profit and loss.
    #[prop(default)]
    pub total: Prop<f64>,
    /// The portfolios.
    #[prop(default)]
    pub portfolios: Prop<Vec<SharedString>>,
    /// Realized and unrealized, one value per portfolio.
    #[prop(default)]
    pub pnl: Prop<Vec<Vec<f64>>>,
    /// Stacked or grouped.
    #[prop(default)]
    pub variant: Prop<PnlByPortfolioVariant>,
}

/// The looks of [`PnlByPortfolio`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PnlByPortfolioVariant {
    /// Stacked.
    #[default]
    Stacked,
    /// Grouped.
    Grouped,
}

/// What a [`PnlByPortfolio`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PnlByPortfolioEvent {
    /// A portfolio was opened.
    #[args(portfolio)]
    Open(u32),
}

/// profit and loss by portfolio: the total, realized and unrealized by portfolio in bars, and each portfolio's figures to open.
#[component]
pub fn PnlByPortfolio(props: PnlByPortfolioProps, cx: Scope<PnlByPortfolioEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = move || props.portfolios.with(|p| p.iter().enumerate().map(|(i, n)| { let r = props.pnl.with(|v| v.first().and_then(|x| x.get(i)).copied().unwrap_or(0.0)); let u = props.pnl.with(|v| v.get(1).and_then(|x| x.get(i)).copied().unwrap_or(0.0));
              vec![n.clone(), SharedString::from(format!("{r:.0}")), SharedString::from(format!("{u:.0}")), SharedString::from(format!("{:.0}", r + u))] }).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    number_display().value(props.total).decimals(0).label(copy::PB_TOTAL()).unit(copy::PB_CURRENCY()).variant(NumberDisplayVariant::Delta).size(Size::Large)
                )
                .child(
                    bar_chart().label(copy::PB_TITLE()).series(split(copy::PB_SERIES())).values(props.pnl).categories(props.portfolios).unit(copy::PB_CURRENCY())
                        .variant(Prop::bind(move || match props.variant.get() { PnlByPortfolioVariant::Stacked => BarChartVariant::Stacked, PnlByPortfolioVariant::Grouped => BarChartVariant::Grouped }))
                )
                .child(
                    data_table().label(copy::PB_TABLE()).columns(split(copy::PB_COLUMNS())).rows(Prop::bind(rows)).empty(copy::PB_EMPTY()).sort(copy::PB_SORT()).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(PnlByPortfolioEvent::Open(*i)))
                )
        })
    })
}
