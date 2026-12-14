//! 2435 PopulationHeatmap: where people are through the day: districts by hour in a heat grid, switched between weekday and weekend. (compose 13cd6e1b)

use ely_nsh_base::{HeatmapVariant, PanelVariant, Size, heatmap, panel, segmented_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PopulationHeatmap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PopulationHeatmapProps {
    /// The districts, one row each.
    #[prop(default)]
    pub districts: Prop<Vec<SharedString>>,
    /// The hours, one column each.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// People in thousands, one list per district.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// 0 weekday, 1 weekend.
    #[prop(default)]
    pub day: Prop<u32>,
    /// Cells or dots.
    #[prop(default)]
    pub variant: Prop<PopulationHeatmapVariant>,
}

/// The looks of [`PopulationHeatmap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PopulationHeatmapVariant {
    /// Cells.
    #[default]
    Cells,
    /// Dots.
    Dots,
}

/// What a [`PopulationHeatmap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PopulationHeatmapEvent {
    /// The day kind was switched.
    #[args(day)]
    Day(u32),
    /// A district row was chosen.
    #[args(district)]
    Select(u32),
}

/// where people are through the day: districts by hour in a heat grid, switched between weekday and weekend.
#[component]
pub fn PopulationHeatmap(props: PopulationHeatmapProps, cx: Scope<PopulationHeatmapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::PH_MAP()).variant(PanelVariant::Inset)
                .child(
                    heatmap().label(copy::PH_MAP()).rows(props.districts).columns(props.hours).values(props.values).legend(split(copy::PH_LEGEND()))
                        .variant(Prop::bind(move || match props.variant.get() { PopulationHeatmapVariant::Cells => HeatmapVariant::Cells, PopulationHeatmapVariant::Dots => HeatmapVariant::Dots }))
                        .on_select(move |i: &u32| cx.emit(PopulationHeatmapEvent::Select(*i)))
                )
                .child(
                    segmented_control().label(copy::PH_DAY()).items(split(copy::PH_DAYS())).value(props.day).size(Size::Small).on_change(move |i: &u32| cx.emit(PopulationHeatmapEvent::Day(*i)))
                )
        })
    })
}
