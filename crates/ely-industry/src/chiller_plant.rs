//! 2282 ChillerPlant: the chiller plant: chilled water supply and return temperatures, plant efficiency in kilowatts per ton on an arc, and each chiller to stage on or off. (compose 0b56c0d9)

use ely_nsh_base::{GaugeChartVariant, SegmentDisplayVariant, Size, StackVariant, gauge_chart, list, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChillerPlant`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChillerPlantProps {
    /// Supply temperature.
    #[prop(default)]
    pub supply: Prop<SharedString>,
    /// Return temperature.
    #[prop(default)]
    pub back: Prop<SharedString>,
    /// Kilowatts per ton.
    #[prop(default)]
    pub efficiency: Prop<f64>,
    /// Each chiller.
    #[prop(default)]
    pub chillers: Prop<Vec<SharedString>>,
    /// Each chiller's state.
    #[prop(default)]
    pub states: Prop<Vec<SharedString>>,
    /// Arc or meter.
    #[prop(default)]
    pub variant: Prop<ChillerPlantVariant>,
}

/// The looks of [`ChillerPlant`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChillerPlantVariant {
    /// An arc.
    #[default]
    Arc,
    /// A meter.
    Meter,
}

/// What a [`ChillerPlant`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChillerPlantEvent {
    /// A chiller was staged.
    #[args(chiller)]
    Stage(u32),
}

/// the chiller plant: chilled water supply and return temperatures, plant efficiency in kilowatts per ton on an arc, and each chiller to stage on or off.
#[component]
pub fn ChillerPlant(props: ChillerPlantProps, cx: Scope<ChillerPlantEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::CH_SUPPLY()).value(props.supply).unit(copy::CH_DEG()).places(4u32).variant(SegmentDisplayVariant::Lcd)
                        )
                        .child(
                            segment_display().label(copy::CH_RETURN()).value(props.back).unit(copy::CH_DEG()).places(4u32).variant(SegmentDisplayVariant::Lcd)
                        )
                )
                .child(
                    gauge_chart().label(copy::CH_EFFICIENCY()).value(props.efficiency).max(1.2).unit(copy::CH_UNIT()).marks(split(copy::CH_MARKS()))
                        .variant(Prop::bind(move || match props.variant.get() { ChillerPlantVariant::Arc => GaugeChartVariant::Arc, ChillerPlantVariant::Meter => GaugeChartVariant::Meter }))
                )
                .child(
                    list().label(copy::CH_CHILLERS()).items(props.chillers).descriptions(props.states).empty(copy::CH_EMPTY()).size(Size::Small).on_select(move |i: &u32| cx.emit(ChillerPlantEvent::Stage(*i)))
                )
        })
    })
}
