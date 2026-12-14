//! 0707 LiveShipmentMap: the parcel's route as dots on a plotted plane, the truck's position marked apart, with its speed and arrival on readouts beside it. (compose ad5a89da)

use ely_nsh_base::{MonoReadoutVariant, ScatterChartVariant, SegmentDisplayVariant, StackVariant, mono_readout, scatter_chart, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LiveShipmentMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LiveShipmentMapProps {
    /// The route's stops as east and north kilometres.
    #[prop(default)]
    pub route: Prop<Vec<Vec<f64>>>,
    /// The stop the truck last passed.
    #[prop(default)]
    pub at: Prop<u32>,
    /// The truck's speed in km/h.
    #[prop(default)]
    pub speed: Prop<f64>,
    /// When it should arrive.
    #[prop(default)]
    pub eta: Prop<SharedString>,
    /// Dots or bubbles.
    #[prop(default)]
    pub variant: Prop<LiveShipmentMapVariant>,
}

/// The looks of [`LiveShipmentMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LiveShipmentMapVariant {
    /// Dots.
    #[default]
    Scatter,
    /// Bubbles.
    Bubble,
}

/// the parcel's route as dots on a plotted plane, the truck's position marked apart, with its speed and arrival on readouts beside it.
#[component]
pub fn LiveShipmentMap(props: LiveShipmentMapProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let points = move || props.route.get().into_iter().enumerate().map(|(i, xy)| [vec![if i as u32 == props.at.get() { 1.0 } else { 0.0 }], xy].concat()).collect::<Vec<_>>();
            stack().variant(StackVariant::Fold)
                .child(
                    scatter_chart().label(copy::LM_MAP()).series(split(copy::LM_SERIES())).units(split(copy::LM_UNITS())).points(Prop::bind(points))
                        .variant(Prop::bind(move || match props.variant.get() { LiveShipmentMapVariant::Scatter => ScatterChartVariant::Scatter, LiveShipmentMapVariant::Bubble => ScatterChartVariant::Bubble }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            segment_display().label(copy::LM_SPEED()).value(Prop::bind(move || SharedString::from(format!("{:.0}", props.speed.get())))).unit(copy::LM_KMH()).places(3).variant(SegmentDisplayVariant::Lcd)
                        )
                        .child(
                            mono_readout().label(copy::LM_ETA()).value(props.eta).variant(MonoReadoutVariant::Frame)
                        )
                )
        })
    })
}
