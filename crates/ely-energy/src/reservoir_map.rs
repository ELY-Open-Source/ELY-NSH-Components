//! 2396 ReservoirMap: the reservoir in plan: the property to show, its value across the grid, and a cell to open. (compose df1b3680)

use ely_nsh_base::{HeatmapVariant, Size, StackVariant, heatmap, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReservoirMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReservoirMapProps {
    /// The property shown.
    #[prop(default)]
    pub property: Prop<u32>,
    /// The grid rows, north to south.
    #[prop(default)]
    pub rows: Prop<Vec<SharedString>>,
    /// The grid columns, west to east.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// The property in each cell, one list per row.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// Cells or dots.
    #[prop(default)]
    pub variant: Prop<ReservoirMapVariant>,
}

/// The looks of [`ReservoirMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReservoirMapVariant {
    /// Cells.
    #[default]
    Cells,
    /// Dots.
    Dots,
}

/// What a [`ReservoirMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReservoirMapEvent {
    /// The property changed.
    #[args(property)]
    Property(u32),
    /// A cell was opened.
    #[args(cell)]
    Open(u32),
}

/// the reservoir in plan: the property to show, its value across the grid, and a cell to open.
#[component]
pub fn ReservoirMap(props: ReservoirMapProps, cx: Scope<ReservoirMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::RV_PROPERTY()).items(split(copy::RV_PROPERTIES())).value(props.property).size(Size::Small).on_change(move |i: &u32| cx.emit(ReservoirMapEvent::Property(*i)))
                )
                .child(
                    heatmap().label(copy::RV_TITLE()).rows(props.rows).columns(props.columns).values(props.values).legend(split(copy::RV_LEGEND()))
                        .variant(Prop::bind(move || match props.variant.get() { ReservoirMapVariant::Cells => HeatmapVariant::Cells, ReservoirMapVariant::Dots => HeatmapVariant::Dots }))
                        .on_select(move |i: &u32| cx.emit(ReservoirMapEvent::Open(*i)))
                )
        })
    })
}
