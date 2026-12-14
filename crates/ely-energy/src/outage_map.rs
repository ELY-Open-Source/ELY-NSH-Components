//! 2306 OutageMap: where the lights are out: totals in a strip, and customers out by area and hour in a grid of cells to open. (compose df1b3680)

use ely_nsh_base::{HeadingVariant, HeatmapVariant, KpiStripVariant, StackVariant, heading, heatmap, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OutageMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OutageMapProps {
    /// Customers out, outages and crews out.
    #[prop(default)]
    pub totals: Prop<Vec<SharedString>>,
    /// The areas.
    #[prop(default)]
    pub areas: Prop<Vec<SharedString>>,
    /// The hours.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// Customers out in each area, one value per hour.
    #[prop(default)]
    pub out: Prop<Vec<Vec<f64>>>,
    /// Cells or dots.
    #[prop(default)]
    pub variant: Prop<OutageMapVariant>,
}

/// The looks of [`OutageMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OutageMapVariant {
    /// Cells.
    #[default]
    Cells,
    /// Dots.
    Dots,
}

/// What a [`OutageMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OutageMapEvent {
    /// A cell was opened.
    #[args(cell)]
    Open(u32),
}

/// where the lights are out: totals in a strip, and customers out by area and hour in a grid of cells to open.
#[component]
pub fn OutageMap(props: OutageMapProps, cx: Scope<OutageMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::OM_HEADING()).variant(HeadingVariant::Section)
                )
                .child(
                    kpi_strip().label(copy::OM_TOTALS()).items(split(copy::OM_ITEMS())).values(props.totals).variant(KpiStripVariant::Ink)
                )
                .child(
                    heatmap().label(copy::OM_TITLE()).rows(props.areas).columns(props.hours).values(props.out).legend(split(copy::OM_LEGEND()))
                        .variant(Prop::bind(move || match props.variant.get() { OutageMapVariant::Cells => HeatmapVariant::Cells, OutageMapVariant::Dots => HeatmapVariant::Dots }))
                        .on_select(move |i: &u32| cx.emit(OutageMapEvent::Open(*i)))
                )
        })
    })
}
