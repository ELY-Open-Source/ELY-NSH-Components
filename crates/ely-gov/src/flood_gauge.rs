//! 2458 FloodGauge: a river gauge: the water level on a dial and in digits, and the level through the day against the warning and danger lines. (compose 5fb7f096)

use ely_nsh_base::{GaugeChartVariant, PanelVariant, Size, StackVariant, gauge_chart, line_chart, mono_readout, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FloodGauge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FloodGaugeProps {
    /// The gauge station.
    #[prop(default)]
    pub station: Prop<SharedString>,
    /// The level now, in metres.
    #[prop(default)]
    pub level: Prop<f64>,
    /// The warning level, in metres.
    #[prop(default)]
    pub warning: Prop<f64>,
    /// The danger level, in metres.
    #[prop(default)]
    pub danger: Prop<f64>,
    /// The level through the day.
    #[prop(default)]
    pub history: Prop<Vec<f64>>,
    /// The hour of each reading.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// An arc or a meter.
    #[prop(default)]
    pub variant: Prop<FloodGaugeVariant>,
}

/// The looks of [`FloodGauge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FloodGaugeVariant {
    /// An arc.
    #[default]
    Arc,
    /// A meter.
    Meter,
}

/// a river gauge: the water level on a dial and in digits, and the level through the day against the warning and danger lines.
#[component]
pub fn FloodGauge(props: FloodGaugeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let state = move || if props.level.get() >= props.danger.get() { copy::FG_DANGER() } else if props.level.get() >= props.warning.get() { copy::FG_WARNING() } else { copy::FG_NORMAL() };
            panel().title(props.station).meta(Prop::bind(move || SharedString::from(state()))).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            gauge_chart().label(copy::FG_DIAL()).value(props.level).max(Prop::bind(move || props.danger.get() * 1.25)).unit(copy::FG_UNIT()).marks(split(copy::FG_ENDS())).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { FloodGaugeVariant::Arc => GaugeChartVariant::Arc, FloodGaugeVariant::Meter => GaugeChartVariant::Meter }))
                        )
                        .child(
                            mono_readout().label(copy::FG_NOW()).value(Prop::bind(move || SharedString::from(format!("{:.2}", props.level.get())))).unit(copy::FG_UNIT()).places(5)
                        )
                )
                .child(
                    line_chart().label(copy::FG_DAY()).series(split(copy::FG_SERIES())).ticks(props.hours).unit(copy::FG_UNIT())
                        .values(Prop::bind(move || { let h = props.history.get(); let n = h.len(); vec![h, vec![props.warning.get(); n], vec![props.danger.get(); n]] }))
                )
        })
    })
}
