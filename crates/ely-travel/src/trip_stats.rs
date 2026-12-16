//! 1841 TripStats: the year in travel: countries, cities, distance and days in a strip, trips by month as bars, and distance by mode as tiles. (compose cd2e5442)

use ely_nsh_base::{BarChartVariant, KpiStripVariant, StackVariant, TreemapVariant, bar_chart, kpi_strip, stack, treemap};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TripStats`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TripStatsProps {
    /// Countries, cities, distance and days, as shown.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// The months.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// Trips each month.
    #[prop(default)]
    pub trips: Prop<Vec<f64>>,
    /// The ways travelled.
    #[prop(default)]
    pub modes: Prop<Vec<SharedString>>,
    /// Distance by each, in km.
    #[prop(default)]
    pub km: Prop<Vec<f64>>,
    /// Tiles or outline tiles.
    #[prop(default)]
    pub variant: Prop<TripStatsVariant>,
}

/// The looks of [`TripStats`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TripStatsVariant {
    /// Tiles.
    #[default]
    Tiles,
    /// Outline tiles.
    Outline,
}

/// the year in travel: countries, cities, distance and days in a strip, trips by month as bars, and distance by mode as tiles.
#[component]
pub fn TripStats(props: TripStatsProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::ST_FIGURES()).items(split(copy::ST_ITEMS())).values(props.figures).variant(KpiStripVariant::Ink)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            bar_chart().label(copy::ST_TRIPS()).series(split(copy::ST_SERIES())).values(Prop::bind(move || vec![props.trips.get()])).categories(props.months).unit(copy::ST_UNIT()).variant(BarChartVariant::Grouped)
                        )
                        .child(
                            treemap().label(copy::ST_MODES()).items(props.modes).values(props.km).unit(copy::ST_KM())
                                .variant(Prop::bind(move || match props.variant.get() { TripStatsVariant::Tiles => TreemapVariant::Tiles, TripStatsVariant::Outline => TreemapVariant::Outline }))
                        )
                )
        })
    })
}
