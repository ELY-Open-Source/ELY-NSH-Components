//! 1523 FloorPlan: the floor as a grid of cells shaded by temperature; a cell picked names its row and column below. (compose 7fde77d6)

use ely_nsh_base::{CaptionVariant, HeatmapVariant, StackVariant, caption, heatmap, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FloorPlan`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FloorPlanProps {
    /// The row names, front to back.
    #[prop(default)]
    pub rows: Prop<Vec<SharedString>>,
    /// The column names, left to right.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// The temperature in each cell, one list per row.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// Cells or dots.
    #[prop(default)]
    pub variant: Prop<FloorPlanVariant>,
}

/// The looks of [`FloorPlan`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FloorPlanVariant {
    /// Cells.
    #[default]
    Cells,
    /// Dots.
    Dots,
}

/// What a [`FloorPlan`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FloorPlanEvent {
    /// A cell was picked: its row times the column count plus its column.
    #[args(cell)]
    Pick(u32),
}

/// the floor as a grid of cells shaded by temperature; a cell picked names its row and column below.
#[component]
pub fn FloorPlan(props: FloorPlanProps, cx: Scope<FloorPlanEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let picked = signal(SharedString::from(copy::FP_NONE()));
            stack().variant(StackVariant::Column)
                .child(
                    heatmap().label(copy::FP_LABEL()).rows(props.rows).columns(props.columns).values(props.values).legend(split(copy::FP_LEGEND()))
                        .variant(Prop::bind(move || match props.variant.get() { FloorPlanVariant::Cells => HeatmapVariant::Cells, FloorPlanVariant::Dots => HeatmapVariant::Dots }))
                        .on_select(move |c: &u32| {
                        let w = props.columns.with(|c| c.len().max(1)) as u32;
                        let row = props.rows.with(|r| r.get((*c / w) as usize).cloned().unwrap_or_default());
                        let col = props.columns.with(|k| k.get((*c % w) as usize).cloned().unwrap_or_default());
                        picked.set(SharedString::from(copy::FP_PICKED().replace("{row}", &row).replace("{column}", &col)));
                        cx.emit(FloorPlanEvent::Pick(*c))
                        })
                )
                .child(
                    caption().text(Prop::bind(move || picked.get())).variant(CaptionVariant::Note)
                )
        })
    })
}
