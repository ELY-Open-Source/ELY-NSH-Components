//! 2589 EvalRunTable: the runs of an eval: the latest score with its change and trend, then each run with its model, score, pass rate and date. (compose 56501100)

use ely_nsh_base::{DataTableVariant, Size, StackVariant, StatCardVariant, data_table, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EvalRunTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EvalRunTableProps {
    /// The latest score.
    #[prop(default)]
    pub score: Prop<SharedString>,
    /// The change from the run before.
    #[prop(default)]
    pub delta: Prop<SharedString>,
    /// Recent scores.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// Each run: run, model, score, pass rate, date.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// A plate or ink.
    #[prop(default)]
    pub variant: Prop<EvalRunTableVariant>,
}

/// The looks of [`EvalRunTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EvalRunTableVariant {
    /// A plate.
    #[default]
    Plate,
    /// Ink.
    Ink,
}

/// What a [`EvalRunTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EvalRunTableEvent {
    /// A run was opened.
    #[args(run)]
    Open(u32),
}

/// the runs of an eval: the latest score with its change and trend, then each run with its model, score, pass rate and date.
#[component]
pub fn EvalRunTable(props: EvalRunTableProps, cx: Scope<EvalRunTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::EV_LATEST()).value(props.score).delta(props.delta).up(copy::EV_UP()).down(copy::EV_DOWN()).period(copy::EV_PERIOD()).trend(props.trend)
                        .variant(Prop::bind(move || match props.variant.get() { EvalRunTableVariant::Plate => StatCardVariant::Plate, EvalRunTableVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    data_table().label(copy::EV_TITLE()).columns(split(copy::EV_COLUMNS())).rows(props.rows).empty(copy::EV_EMPTY()).sort(copy::EV_SORT()).variant(DataTableVariant::Striped).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(EvalRunTableEvent::Open(*i)))
                )
        })
    })
}
