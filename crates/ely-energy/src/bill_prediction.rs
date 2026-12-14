//! 2377 BillPrediction: the next bill: the bill expected and its change, how far through the billing period, and the cost so far against the projection. (compose df1b3680)

use ely_nsh_base::{LineChartVariant, ProgressBarVariant, StackVariant, StatCardVariant, line_chart, progress_bar, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BillPrediction`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BillPredictionProps {
    /// The bill expected.
    #[prop(default)]
    pub predicted: Prop<SharedString>,
    /// The change from the last bill.
    #[prop(default)]
    pub delta: Prop<SharedString>,
    /// How far through the period, in percent.
    #[prop(default)]
    pub elapsed: Prop<f64>,
    /// The days of the period.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Cost so far and the projection, one value per day.
    #[prop(default)]
    pub cost: Prop<Vec<Vec<f64>>>,
    /// A plate or ink.
    #[prop(default)]
    pub variant: Prop<BillPredictionVariant>,
}

/// The looks of [`BillPrediction`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BillPredictionVariant {
    /// A plate.
    #[default]
    Plate,
    /// Ink.
    Ink,
}

/// the next bill: the bill expected and its change, how far through the billing period, and the cost so far against the projection.
#[component]
pub fn BillPrediction(props: BillPredictionProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::BP_PREDICTED()).value(props.predicted).delta(props.delta).up(copy::BP_UP()).down(copy::BP_DOWN()).period(copy::BP_PERIOD())
                        .variant(Prop::bind(move || match props.variant.get() { BillPredictionVariant::Plate => StatCardVariant::Plate, BillPredictionVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    progress_bar().label(copy::BP_ELAPSED()).value(props.elapsed).format(copy::BP_FORMAT()).variant(ProgressBarVariant::Scan)
                )
                .child(
                    line_chart().label(copy::BP_TITLE()).series(split(copy::BP_SERIES())).values(props.cost).ticks(props.days).unit(copy::BP_CURRENCY()).variant(LineChartVariant::Area)
                )
        })
    })
}
