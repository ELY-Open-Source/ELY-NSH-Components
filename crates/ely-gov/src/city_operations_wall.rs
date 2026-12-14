//! 2432 CityOperationsWall: the city operations wall: the headline readings in a strip, a trend of today's events, and the latest alerts in a log. (compose 13cd6e1b)

use ely_nsh_base::{KpiStripVariant, LineChartVariant, LogViewerVariant, PanelVariant, kpi_strip, line_chart, log_viewer, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CityOperationsWall`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CityOperationsWallProps {
    /// The reading names.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The readings with their units.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Events per hour today.
    #[prop(default)]
    pub trend: Prop<Vec<f64>>,
    /// The hour of each trend point.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// Alert lines, oldest first, each `LEVEL: message`.
    #[prop(default)]
    pub alerts: Prop<Vec<SharedString>>,
    /// A strip or ink readings.
    #[prop(default)]
    pub variant: Prop<CityOperationsWallVariant>,
}

/// The looks of [`CityOperationsWall`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CityOperationsWallVariant {
    /// A strip.
    #[default]
    Strip,
    /// Ink.
    Ink,
}

/// the city operations wall: the headline readings in a strip, a trend of today's events, and the latest alerts in a log.
#[component]
pub fn CityOperationsWall(props: CityOperationsWallProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::CO_TITLE()).meta(copy::CO_META()).variant(PanelVariant::Ink)
                .child(
                    kpi_strip().label(copy::CO_READINGS()).items(props.items).values(props.values)
                        .variant(Prop::bind(move || match props.variant.get() { CityOperationsWallVariant::Strip => KpiStripVariant::Strip, CityOperationsWallVariant::Ink => KpiStripVariant::Ink }))
                )
                .child(
                    line_chart().label(copy::CO_TREND()).series(split(copy::CO_SERIES())).values(Prop::bind(move || vec![props.trend.get()])).ticks(props.hours).unit(copy::CO_UNIT()).variant(LineChartVariant::Area)
                )
                .child(
                    log_viewer().label(copy::CO_ALERTS()).lines(props.alerts).placeholder(copy::CO_FILTER()).levels(split(copy::CO_LEVELS())).follow(copy::CO_FOLLOW()).paused(copy::CO_PAUSED()).variant(LogViewerVariant::Console)
                )
        })
    })
}
