//! 1701 BatteryHealth: the battery's health: what is left of its first capacity on a dial, how it has faded, and its cycles and last check. (compose eaaaed5c)

use ely_nsh_base::{DescriptionListVariant, GaugeChartVariant, StackVariant, description_list, gauge_chart, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BatteryHealth`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BatteryHealthProps {
    /// The capacity left, 0 to 100.
    #[prop(default)]
    pub health: Prop<f64>,
    /// The capacity over time, oldest first.
    #[prop(default)]
    pub trend: Prop<Vec<f64>>,
    /// The cycles, capacity and last check, as shown.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// An arc or meter dial.
    #[prop(default)]
    pub variant: Prop<BatteryHealthVariant>,
}

/// The looks of [`BatteryHealth`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BatteryHealthVariant {
    /// An arc.
    #[default]
    Arc,
    /// A meter.
    Meter,
}

/// the battery's health: what is left of its first capacity on a dial, how it has faded, and its cycles and last check.
#[component]
pub fn BatteryHealth(props: BatteryHealthProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            gauge_chart().label(copy::BH_LABEL()).value(props.health).max(100.0).unit(copy::BH_UNIT()).marks(split(copy::BH_MARKS()))
                                .variant(Prop::bind(move || match props.variant.get() { BatteryHealthVariant::Arc => GaugeChartVariant::Arc, BatteryHealthVariant::Meter => GaugeChartVariant::Meter }))
                        )
                        .child(
                            sparkline().label(copy::BH_TREND()).values(props.trend).unit(copy::BH_UNIT())
                        )
                )
                .child(
                    description_list().title(copy::BH_DETAILS()).terms(split(copy::BH_TERMS())).details(props.details).variant(DescriptionListVariant::Rows)
                )
        })
    })
}
