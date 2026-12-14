//! 0801 ExceptionReport: a period's shipment exceptions: their causes as a funnel from most to least, the active filters as removable tags, and each exception in a table. (compose ad5a89da)

use ely_nsh_base::{DataTableVariant, FilterBarVariant, FunnelChartVariant, Size, StackVariant, data_table, filter_bar, funnel_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ExceptionReport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ExceptionReportProps {
    /// The causes, most first.
    #[prop(default)]
    pub causes: Prop<Vec<SharedString>>,
    /// How many of each.
    #[prop(default)]
    pub counts: Prop<Vec<f64>>,
    /// The filters applied.
    #[prop(default)]
    pub filters: Prop<Vec<SharedString>>,
    /// Each exception: waybill, cause, carrier, date.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Centred or stepped funnel.
    #[prop(default)]
    pub variant: Prop<ExceptionReportVariant>,
}

/// The looks of [`ExceptionReport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ExceptionReportVariant {
    /// A centred funnel.
    #[default]
    Centered,
    /// A stepped funnel.
    Steps,
}

/// What a [`ExceptionReport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ExceptionReportEvent {
    /// A filter was removed.
    #[args(filter)]
    Remove(u32),
    /// The filters were cleared.
    Clear,
    /// An exception was opened.
    #[args(exception)]
    Open(u32),
}

/// a period's shipment exceptions: their causes as a funnel from most to least, the active filters as removable tags, and each exception in a table.
#[component]
pub fn ExceptionReport(props: ExceptionReportProps, cx: Scope<ExceptionReportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    filter_bar().label(copy::ER_FILTERS()).filters(props.filters).add(copy::ER_ADD()).clear(copy::ER_CLEAR()).remove(copy::ER_REMOVE()).count(copy::ER_COUNT())
                        .results(Prop::bind(move || props.rows.with(|r| r.len()) as u32)).variant(FilterBarVariant::Strip)
                        .on_remove(move |i: &u32| cx.emit(ExceptionReportEvent::Remove(*i))).on_clear(move || cx.emit(ExceptionReportEvent::Clear))
                )
                .child(
                    funnel_chart().label(copy::ER_CAUSES()).stages(props.causes).values(props.counts).unit(copy::ER_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { ExceptionReportVariant::Centered => FunnelChartVariant::Centered, ExceptionReportVariant::Steps => FunnelChartVariant::Steps }))
                )
                .child(
                    data_table().label(copy::ER_TABLE()).columns(split(copy::ER_COLUMNS())).rows(props.rows).empty(copy::ER_EMPTY()).variant(DataTableVariant::Striped).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(ExceptionReportEvent::Open(*i)))
                )
        })
    })
}
