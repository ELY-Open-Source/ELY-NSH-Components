//! 0800 CarrierScorecard: carriers scored on on-time, damage, cost, claims and tracking as overlaid webs, and the same scores in a table that opens a carrier. (compose ad5a89da)

use ely_nsh_base::{DataTableVariant, RadarChartVariant, Size, StackVariant, data_table, radar_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CarrierScorecard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CarrierScorecardProps {
    /// The carriers.
    #[prop(default)]
    pub carriers: Prop<Vec<SharedString>>,
    /// Each carrier's score per measure, 0 to 100.
    #[prop(default)]
    pub scores: Prop<Vec<Vec<f64>>>,
    /// Filled or outlined webs.
    #[prop(default)]
    pub variant: Prop<CarrierScorecardVariant>,
}

/// The looks of [`CarrierScorecard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CarrierScorecardVariant {
    /// Filled webs.
    #[default]
    Filled,
    /// Outlined webs.
    Outline,
}

/// What a [`CarrierScorecard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CarrierScorecardEvent {
    /// A carrier was opened.
    #[args(carrier)]
    Open(u32),
}

/// carriers scored on on-time, damage, cost, claims and tracking as overlaid webs, and the same scores in a table that opens a carrier.
#[component]
pub fn CarrierScorecard(props: CarrierScorecardProps, cx: Scope<CarrierScorecardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = move || props.carriers.with(|c| props.scores.with(|s| c.iter().enumerate().map(|(i, name)| std::iter::once(name.clone()).chain(s.get(i).cloned().unwrap_or_default().into_iter().map(|x| SharedString::from(format!("{x:.0}")))).collect::<Vec<_>>()).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    radar_chart().label(copy::CQ_WEB()).axes(split(copy::CQ_MEASURES())).series(props.carriers).values(props.scores)
                        .variant(Prop::bind(move || match props.variant.get() { CarrierScorecardVariant::Filled => RadarChartVariant::Filled, CarrierScorecardVariant::Outline => RadarChartVariant::Outline }))
                )
                .child(
                    data_table().label(copy::CQ_TABLE()).columns(split(copy::CQ_COLUMNS())).rows(Prop::bind(rows)).empty(copy::CQ_EMPTY()).variant(DataTableVariant::Ledger).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(CarrierScorecardEvent::Open(*i)))
                )
        })
    })
}
