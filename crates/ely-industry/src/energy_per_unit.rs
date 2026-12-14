//! 2287 EnergyPerUnit: energy per unit made: this month's figure with its change and trend, and each line's figure against last month. (compose 0b56c0d9)

use ely_nsh_base::{BarChartVariant, HeadingVariant, StackVariant, StatCardVariant, bar_chart, heading, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EnergyPerUnit`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EnergyPerUnitProps {
    /// This month's energy per unit.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The change from last month.
    #[prop(default)]
    pub delta: Prop<SharedString>,
    /// Monthly figures, oldest first.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// Each line.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Last month and this month for each line.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// Plate or ink card.
    #[prop(default)]
    pub variant: Prop<EnergyPerUnitVariant>,
}

/// The looks of [`EnergyPerUnit`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EnergyPerUnitVariant {
    /// A plate card.
    #[default]
    Plate,
    /// An ink card.
    Ink,
}

/// energy per unit made: this month's figure with its change and trend, and each line's figure against last month.
#[component]
pub fn EnergyPerUnit(props: EnergyPerUnitProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::EU_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    stat_card().label(copy::EU_TITLE()).value(props.value).delta(props.delta).up(copy::EU_UP()).down(copy::EU_DOWN()).period(copy::EU_PERIOD()).trend(props.trend)
                        .variant(Prop::bind(move || match props.variant.get() { EnergyPerUnitVariant::Plate => StatCardVariant::Plate, EnergyPerUnitVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    bar_chart().label(copy::EU_LINES()).series(split(copy::EU_SERIES())).categories(props.lines).values(props.values).unit(copy::EU_UNIT()).variant(BarChartVariant::Grouped)
                )
        })
    })
}
