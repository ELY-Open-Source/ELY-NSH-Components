//! 0728 PickPathMap: the shortest walk through a pick: the stops plotted on the floor, the stops in walking order, and the stops, metres and minutes as readings. (compose ad5a89da)

use ely_nsh_base::{KpiStripVariant, ListVariant, ScatterChartVariant, Size, StackVariant, kpi_strip, list, scatter_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PickPathMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PickPathMapProps {
    /// The bins, in walking order.
    #[prop(default)]
    pub stops: Prop<Vec<SharedString>>,
    /// Each stop's place on the floor in metres.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// Stops, metres and minutes.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Dots or bubbles.
    #[prop(default)]
    pub variant: Prop<PickPathMapVariant>,
}

/// The looks of [`PickPathMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PickPathMapVariant {
    /// Dots.
    #[default]
    Scatter,
    /// Bubbles.
    Bubble,
}

/// What a [`PickPathMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PickPathMapEvent {
    /// A stop was picked.
    #[args(stop)]
    Select(u32),
}

/// the shortest walk through a pick: the stops plotted on the floor, the stops in walking order, and the stops, metres and minutes as readings.
#[component]
pub fn PickPathMap(props: PickPathMapProps, cx: Scope<PickPathMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::PH_READINGS()).items(split(copy::PH_NAMES())).values(props.values).variant(KpiStripVariant::Strip)
                )
                .child(
                    scatter_chart().label(copy::PH_MAP()).series(split(copy::PH_SERIES())).units(split(copy::PH_UNITS()))
                        .points(Prop::bind(move || props.points.get().into_iter().map(|xy| [vec![0.0], xy].concat()).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { PickPathMapVariant::Scatter => ScatterChartVariant::Scatter, PickPathMapVariant::Bubble => ScatterChartVariant::Bubble }))
                )
                .child(
                    list().label(copy::PH_ORDER()).items(props.stops).empty(copy::PH_EMPTY()).variant(ListVariant::Index).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(PickPathMapEvent::Select(*i)))
                )
        })
    })
}
