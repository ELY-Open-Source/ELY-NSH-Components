//! 2486 OdMatrix: origin and destination trips: trips between every pair of zones in a pivot, and the flows from each origin drawn as bands. (compose 13cd6e1b)

use ely_nsh_base::{PivotTableVariant, SankeyChartVariant, StackVariant, pivot_table, sankey_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OdMatrix`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OdMatrixProps {
    /// The zones.
    #[prop(default)]
    pub zones: Prop<Vec<SharedString>>,
    /// Trips from each zone to each zone.
    #[prop(default)]
    pub trips: Prop<Vec<Vec<f64>>>,
    /// A heat or plain table.
    #[prop(default)]
    pub variant: Prop<OdMatrixVariant>,
}

/// The looks of [`OdMatrix`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OdMatrixVariant {
    /// Heat cells.
    #[default]
    Heat,
    /// Plain cells.
    Plain,
}

/// What a [`OdMatrix`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OdMatrixEvent {
    /// An origin row was chosen.
    #[args(origin)]
    Select(u32),
}

/// origin and destination trips: trips between every pair of zones in a pivot, and the flows from each origin drawn as bands.
#[component]
pub fn OdMatrix(props: OdMatrixProps, cx: Scope<OdMatrixEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let links = move || { let n = props.zones.with(|z| z.len()); props.trips.with(|t| t.iter().enumerate().flat_map(|(a, row)| row.iter().enumerate().filter(move |(b, v)| a != *b && **v > 0.0).map(move |(b, v)| vec![a as f64, (n + b) as f64, *v])).collect::<Vec<_>>()) };
            let nodes = move || props.zones.with(|z| z.iter().cloned().chain(z.iter().map(|x| SharedString::from(copy::OD_TO().replace("{zone}", x)))).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    pivot_table().label(copy::OD_TABLE()).row_field(copy::OD_FROM()).column_field(copy::OD_DEST()).rows(props.zones).columns(props.zones).values(props.trips).total(copy::OD_TOTAL())
                        .variant(Prop::bind(move || match props.variant.get() { OdMatrixVariant::Heat => PivotTableVariant::Heat, OdMatrixVariant::Plain => PivotTableVariant::Plain }))
                        .on_select(move |i: &u32| cx.emit(OdMatrixEvent::Select(*i)))
                )
                .child(
                    sankey_chart().label(copy::OD_FLOWS()).nodes(Prop::bind(nodes)).links(Prop::bind(links)).unit(copy::OD_UNIT()).variant(SankeyChartVariant::Flow)
                )
        })
    })
}
