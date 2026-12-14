//! 2460 FireSpreadModel: a wildfire spread forecast: the weather driving it, the chance of fire reaching each sector by hour in a grid, and the burned area over the hours. (compose 13cd6e1b)

use ely_nsh_base::{HeatmapVariant, KpiStripVariant, LineChartVariant, StackVariant, heatmap, kpi_strip, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FireSpreadModel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FireSpreadModelProps {
    /// Wind, direction, humidity and temperature.
    #[prop(default)]
    pub conditions: Prop<Vec<SharedString>>,
    /// The sectors, one row each.
    #[prop(default)]
    pub sectors: Prop<Vec<SharedString>>,
    /// The forecast hours.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// The chance of fire, 0 to 100, one list per sector.
    #[prop(default)]
    pub chance: Prop<Vec<Vec<f64>>>,
    /// The burned area at each hour, in hectares.
    #[prop(default)]
    pub burned: Prop<Vec<f64>>,
    /// Cells or dots.
    #[prop(default)]
    pub variant: Prop<FireSpreadModelVariant>,
}

/// The looks of [`FireSpreadModel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FireSpreadModelVariant {
    /// Cells.
    #[default]
    Cells,
    /// Dots.
    Dots,
}

/// What a [`FireSpreadModel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FireSpreadModelEvent {
    /// A sector was chosen.
    #[args(sector)]
    Select(u32),
}

/// a wildfire spread forecast: the weather driving it, the chance of fire reaching each sector by hour in a grid, and the burned area over the hours.
#[component]
pub fn FireSpreadModel(props: FireSpreadModelProps, cx: Scope<FireSpreadModelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::FS_WEATHER()).items(split(copy::FS_TERMS())).values(props.conditions).variant(KpiStripVariant::Strip)
                )
                .child(
                    heatmap().label(copy::FS_GRID()).rows(props.sectors).columns(props.hours).values(props.chance).legend(split(copy::FS_LEGEND()))
                        .variant(Prop::bind(move || match props.variant.get() { FireSpreadModelVariant::Cells => HeatmapVariant::Cells, FireSpreadModelVariant::Dots => HeatmapVariant::Dots }))
                        .on_select(move |i: &u32| cx.emit(FireSpreadModelEvent::Select(*i)))
                )
                .child(
                    line_chart().label(copy::FS_AREA()).series(split(copy::FS_SERIES())).values(Prop::bind(move || vec![props.burned.get()])).ticks(props.hours).unit(copy::FS_UNIT()).variant(LineChartVariant::Area)
                )
        })
    })
}
