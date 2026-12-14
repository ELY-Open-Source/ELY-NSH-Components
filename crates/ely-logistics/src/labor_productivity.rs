//! 0808 LaborProductivity: units per hour per zone as box plots of every worker's rate, and the top workers in a table. (compose ad5a89da)

use ely_nsh_base::{BoxPlotVariant, DataTableVariant, Size, StackVariant, box_plot, data_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LaborProductivity`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LaborProductivityProps {
    /// The zones.
    #[prop(default)]
    pub zones: Prop<Vec<SharedString>>,
    /// Each zone's workers' units per hour.
    #[prop(default)]
    pub rates: Prop<Vec<Vec<f64>>>,
    /// The top workers: name, zone, rate.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Boxes or points.
    #[prop(default)]
    pub variant: Prop<LaborProductivityVariant>,
}

/// The looks of [`LaborProductivity`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LaborProductivityVariant {
    /// Boxes.
    #[default]
    Box,
    /// Points.
    Points,
}

/// What a [`LaborProductivity`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LaborProductivityEvent {
    /// A worker was opened.
    #[args(worker)]
    Open(u32),
}

/// units per hour per zone as box plots of every worker's rate, and the top workers in a table.
#[component]
pub fn LaborProductivity(props: LaborProductivityProps, cx: Scope<LaborProductivityEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    box_plot().label(copy::LA_CHART()).groups(props.zones).values(props.rates).unit(copy::LA_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { LaborProductivityVariant::Box => BoxPlotVariant::Box, LaborProductivityVariant::Points => BoxPlotVariant::Points }))
                )
                .child(
                    data_table().label(copy::LA_TOP()).columns(split(copy::LA_COLUMNS())).rows(props.rows).empty(copy::LA_EMPTY()).variant(DataTableVariant::Outline).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(LaborProductivityEvent::Open(*i)))
                )
        })
    })
}
