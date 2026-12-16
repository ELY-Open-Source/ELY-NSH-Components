//! 2452 IncidentMapGov: the incident map: incidents plotted by kind with a legend to read them, and every incident with its place, time and level in a table. (compose 5fb7f096)

use ely_nsh_base::{ChartLegendVariant, DataTableVariant, ScatterChartVariant, Size, StackVariant, chart_legend, data_table, scatter_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IncidentMapGov`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IncidentMapGovProps {
    /// The incident kinds.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Each incident: kind, east, north, size.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// Each incident: what, where, when, level.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Dots or bubbles.
    #[prop(default)]
    pub variant: Prop<IncidentMapGovVariant>,
}

/// The looks of [`IncidentMapGov`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IncidentMapGovVariant {
    /// Dots.
    #[default]
    Scatter,
    /// Bubbles.
    Bubble,
}

/// What a [`IncidentMapGov`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IncidentMapGovEvent {
    /// An incident was chosen.
    #[args(incident)]
    Select(u32),
}

/// the incident map: incidents plotted by kind with a legend to read them, and every incident with its place, time and level in a table.
#[component]
pub fn IncidentMapGov(props: IncidentMapGovProps, cx: Scope<IncidentMapGovEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    scatter_chart().label(copy::IM_MAP()).series(props.kinds).points(props.points).units(split(copy::IM_UNITS()))
                        .variant(Prop::bind(move || match props.variant.get() { IncidentMapGovVariant::Scatter => ScatterChartVariant::Scatter, IncidentMapGovVariant::Bubble => ScatterChartVariant::Bubble }))
                )
                .child(
                    chart_legend().label(copy::IM_LEGEND()).items(props.kinds).hidden(copy::IM_HIDDEN()).variant(ChartLegendVariant::Row)
                )
                .child(
                    data_table().label(copy::IM_TABLE()).columns(split(copy::IM_COLUMNS())).rows(props.rows).empty(copy::IM_NONE()).sort(copy::IM_SORT()).variant(DataTableVariant::Striped).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(IncidentMapGovEvent::Select(*i)))
                )
        })
    })
}
