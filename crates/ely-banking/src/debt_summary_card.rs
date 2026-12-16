//! 0563 DebtSummaryCard: all debt together: the total with its change and trend, each kind's share as a donut, monthly payments and average rate in a strip. (compose e926d1c2)

use ely_nsh_base::{PieChartVariant, StackVariant, StatCardVariant, kpi_strip, pie_chart, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DebtSummaryCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DebtSummaryCardProps {
    /// Total debt, as the caller writes it.
    #[prop(default)]
    pub total: Prop<SharedString>,
    /// The change on last month, signed.
    #[prop(default)]
    pub change: Prop<SharedString>,
    /// Total debt over recent months, oldest first.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// The kinds of debt.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Owed on each kind.
    #[prop(default)]
    pub amounts: Prop<Vec<f64>>,
    /// Monthly payments and average rate, as the caller writes them.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Plate or ink card.
    #[prop(default)]
    pub variant: Prop<DebtSummaryCardVariant>,
}

/// The looks of [`DebtSummaryCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DebtSummaryCardVariant {
    /// A plate card.
    #[default]
    Plate,
    /// An inverted card.
    Ink,
}

/// all debt together: the total with its change and trend, each kind's share as a donut, monthly payments and average rate in a strip.
#[component]
pub fn DebtSummaryCard(props: DebtSummaryCardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::DS_TOTAL()).value(props.total).delta(props.change).up(copy::DS_UP()).down(copy::DS_DOWN()).period(copy::DS_PERIOD()).trend(props.trend)
                        .variant(Prop::bind(move || match props.variant.get() { DebtSummaryCardVariant::Plate => StatCardVariant::Plate, DebtSummaryCardVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    pie_chart().label(copy::DS_KINDS()).slices(props.kinds).values(props.amounts).total(copy::DS_OWED()).variant(PieChartVariant::Donut)
                )
                .child(
                    kpi_strip().label(copy::DS_FIGURES()).items(split(copy::DS_FIGURE_NAMES())).values(props.figures)
                )
        })
    })
}
