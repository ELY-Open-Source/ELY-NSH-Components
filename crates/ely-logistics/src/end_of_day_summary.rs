//! 0797 EndOfDaySummary: the day closed out: delivered, failed, kilometres and hours as readings, the outcomes as a donut, parcels going back to the depot listed, the shift ended by holding. (compose ad5a89da)

use ely_nsh_base::{HoldButtonVariant, KpiStripVariant, ListVariant, PanelVariant, PieChartVariant, Size, hold_button, kpi_strip, list, panel, pie_chart};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EndOfDaySummary`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EndOfDaySummaryProps {
    /// Delivered, failed, kilometres and hours.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Parcels delivered, left with a neighbour, in a locker, failed.
    #[prop(default)]
    pub outcomes: Prop<Vec<f64>>,
    /// Parcels going back.
    #[prop(default)]
    pub returns: Prop<Vec<SharedString>>,
    /// A pie or donut.
    #[prop(default)]
    pub variant: Prop<EndOfDaySummaryVariant>,
}

/// The looks of [`EndOfDaySummary`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EndOfDaySummaryVariant {
    /// A donut.
    #[default]
    Donut,
    /// A pie.
    Pie,
}

/// What a [`EndOfDaySummary`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EndOfDaySummaryEvent {
    /// The shift was ended.
    End,
}

/// the day closed out: delivered, failed, kilometres and hours as readings, the outcomes as a donut, parcels going back to the depot listed, the shift ended by holding.
#[component]
pub fn EndOfDaySummary(props: EndOfDaySummaryProps, cx: Scope<EndOfDaySummaryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::ED_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    kpi_strip().label(copy::ED_READINGS()).items(split(copy::ED_NAMES())).values(props.values).variant(KpiStripVariant::Ink)
                )
                .child(
                    pie_chart().label(copy::ED_OUTCOMES()).slices(split(copy::ED_SLICES())).values(props.outcomes).unit(copy::ED_UNIT()).total(copy::ED_TOTAL())
                        .variant(Prop::bind(move || match props.variant.get() { EndOfDaySummaryVariant::Donut => PieChartVariant::Donut, EndOfDaySummaryVariant::Pie => PieChartVariant::Pie }))
                )
                .child(
                    list().label(copy::ED_RETURNS()).items(props.returns).empty(copy::ED_NONE()).variant(ListVariant::Index).size(Size::Small)
                )
                .child(
                    hold_button().label(copy::ED_END()).variant(HoldButtonVariant::Confirm).on_confirm(move || cx.emit(EndOfDaySummaryEvent::End))
                )
        })
    })
}
