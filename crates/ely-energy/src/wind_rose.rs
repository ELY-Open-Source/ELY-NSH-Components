//! 2326 WindRose: a wind rose: how often the wind blows from each direction in each speed band, and the prevailing direction. (compose df1b3680)

use ely_nsh_base::{MonoReadoutVariant, RadarChartVariant, StackVariant, mono_readout, radar_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WindRose`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WindRoseProps {
    /// The speed bands.
    #[prop(default)]
    pub bands: Prop<Vec<SharedString>>,
    /// Each band's share from each direction, north first, clockwise.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The prevailing direction.
    #[prop(default)]
    pub prevailing: Prop<SharedString>,
    /// Filled or outline.
    #[prop(default)]
    pub variant: Prop<WindRoseVariant>,
}

/// The looks of [`WindRose`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WindRoseVariant {
    /// Filled.
    #[default]
    Filled,
    /// Outline.
    Outline,
}

/// a wind rose: how often the wind blows from each direction in each speed band, and the prevailing direction.
#[component]
pub fn WindRose(props: WindRoseProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    radar_chart().label(copy::WR_TITLE()).axes(split(copy::WR_DIRECTIONS())).series(props.bands).values(props.values)
                        .variant(Prop::bind(move || match props.variant.get() { WindRoseVariant::Filled => RadarChartVariant::Filled, WindRoseVariant::Outline => RadarChartVariant::Outline }))
                )
                .child(
                    mono_readout().label(copy::WR_PREVAILING()).value(props.prevailing).places(4).variant(MonoReadoutVariant::Frame)
                )
        })
    })
}
