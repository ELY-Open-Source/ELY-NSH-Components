//! 1561 SolarProduction: the solar panels: the output now against yesterday with today's trace, and the output each hour. (compose 7fde77d6)

use ely_nsh_base::{BarChartVariant, StackVariant, StatCardVariant, bar_chart, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SolarProduction`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SolarProductionProps {
    /// The output now, as shown.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The change against yesterday, signed.
    #[prop(default)]
    pub delta: Prop<SharedString>,
    /// Today's output, oldest first.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// The hours.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// The output each hour, in kWh.
    #[prop(default)]
    pub output: Prop<Vec<f64>>,
    /// A plate or ink card.
    #[prop(default)]
    pub variant: Prop<SolarProductionVariant>,
}

/// The looks of [`SolarProduction`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SolarProductionVariant {
    /// A plate.
    #[default]
    Plate,
    /// Ink.
    Ink,
}

/// the solar panels: the output now against yesterday with today's trace, and the output each hour.
#[component]
pub fn SolarProduction(props: SolarProductionProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::SO_NOW()).value(props.value).delta(props.delta).up(copy::SO_UP()).down(copy::SO_DOWN()).period(copy::SO_PERIOD()).trend(props.trend)
                        .variant(Prop::bind(move || match props.variant.get() { SolarProductionVariant::Plate => StatCardVariant::Plate, SolarProductionVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    bar_chart().label(copy::SO_HOURLY()).series(split(copy::SO_SERIES())).values(Prop::bind(move || vec![props.output.get()])).categories(props.hours).unit(copy::SO_UNIT()).variant(BarChartVariant::Grouped)
                )
        })
    })
}
