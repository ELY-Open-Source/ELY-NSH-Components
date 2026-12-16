//! 0479 SpendingSummary: what was spent this week, month or year against the budget, a bar of the budget used and a trace of the days. (compose e926d1c2)

use ely_nsh_base::{PanelVariant, ProgressBarVariant, Size, number_display, panel, progress_bar, segmented_control, sparkline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SpendingSummary`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SpendingSummaryProps {
    /// Spent this week, month and year.
    #[prop(default)]
    pub spent: Prop<Vec<f64>>,
    /// The budget for the week, month and year.
    #[prop(default)]
    pub budgets: Prop<Vec<f64>>,
    /// Spending per day, oldest first.
    #[prop(default)]
    pub daily: Prop<Vec<f64>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Filled or celled budget bar.
    #[prop(default)]
    pub variant: Prop<SpendingSummaryVariant>,
}

/// The looks of [`SpendingSummary`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpendingSummaryVariant {
    /// A filled bar.
    #[default]
    Fill,
    /// A bar of cells.
    Cells,
}

/// What a [`SpendingSummary`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SpendingSummaryEvent {
    /// Week, month or year was chosen.
    #[args(index)]
    Period(u32),
}

/// what was spent this week, month or year against the budget, a bar of the budget used and a trace of the days.
#[component]
pub fn SpendingSummary(props: SpendingSummaryProps, cx: Scope<SpendingSummaryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let period = signal(1u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = move |v: Vec<f64>| v.get(period.get() as usize).copied().unwrap_or_default();
            panel().title(copy::SS_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    segmented_control().label(copy::SS_PERIOD()).items(split(copy::SS_PERIODS())).value(Prop::bind(move || period.get()))
                        .on_change(move |i: &u32| { period.set(*i); cx.emit(SpendingSummaryEvent::Period(*i)) })
                )
                .child(
                    number_display().value(Prop::bind(move || at(props.spent.get()))).decimals(2).label(copy::SS_SPENT()).unit(props.currency)
                )
                .child(
                    progress_bar().label(copy::SS_BUDGET()).format(copy::SS_USED())
                        .value(Prop::bind(move || { let b = at(props.budgets.get()); if b > 0.0 { (at(props.spent.get()) / b * 100.0).min(100.0) } else { 0.0 } }))
                        .variant(Prop::bind(move || match props.variant.get() { SpendingSummaryVariant::Fill => ProgressBarVariant::Fill, SpendingSummaryVariant::Cells => ProgressBarVariant::Cells }))
                )
                .child(
                    sparkline().label(copy::SS_DAILY()).values(props.daily).unit(props.currency).size(Size::Large)
                )
        })
    })
}
