//! 1568 TemperatureMap: each room's temperature against its set point on one radar, room by room around the dial. (compose 7fde77d6)

use ely_nsh_base::{ChartLegendVariant, RadarChartVariant, StackVariant, chart_legend, radar_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TemperatureMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TemperatureMapProps {
    /// The rooms, clockwise from the top.
    #[prop(default)]
    pub rooms: Prop<Vec<SharedString>>,
    /// The temperatures now and the set points, one per room.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// Filled or outline shapes.
    #[prop(default)]
    pub variant: Prop<TemperatureMapVariant>,
}

/// The looks of [`TemperatureMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TemperatureMapVariant {
    /// Filled shapes.
    #[default]
    Filled,
    /// Outline shapes.
    Outline,
}

/// each room's temperature against its set point on one radar, room by room around the dial.
#[component]
pub fn TemperatureMap(props: TemperatureMapProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    radar_chart().label(copy::TM_LABEL()).axes(props.rooms).series(split(copy::TM_SERIES())).values(props.values)
                        .variant(Prop::bind(move || match props.variant.get() { TemperatureMapVariant::Filled => RadarChartVariant::Filled, TemperatureMapVariant::Outline => RadarChartVariant::Outline }))
                )
                .child(
                    chart_legend().label(copy::TM_LEGEND()).items(split(copy::TM_SERIES())).hidden(copy::TM_HIDDEN()).variant(ChartLegendVariant::Row)
                )
        })
    })
}
