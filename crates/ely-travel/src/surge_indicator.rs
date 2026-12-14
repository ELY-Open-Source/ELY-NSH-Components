//! 1747 SurgeIndicator: busy pricing: the multiplier on a gauge, why prices are up, how demand has moved, and a key to be told when it falls. (compose f117ead0)

use ely_nsh_base::{ButtonVariant, GaugeChartVariant, StackVariant, StatCardVariant, TextVariant, button, gauge_chart, stack, stat_card, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SurgeIndicator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SurgeIndicatorProps {
    /// The multiplier, 1 to 3.
    #[prop(default)]
    pub value: Prop<f64>,
    /// Demand over the last hour, oldest first.
    #[prop(default)]
    pub demand: Prop<Vec<f32>>,
    /// An arc or a meter.
    #[prop(default)]
    pub variant: Prop<SurgeIndicatorVariant>,
}

/// The looks of [`SurgeIndicator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SurgeIndicatorVariant {
    /// An arc.
    #[default]
    Arc,
    /// A meter.
    Meter,
}

/// What a [`SurgeIndicator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SurgeIndicatorEvent {
    /// Tell me was pressed.
    Notify,
}

/// busy pricing: the multiplier on a gauge, why prices are up, how demand has moved, and a key to be told when it falls.
#[component]
pub fn SurgeIndicator(props: SurgeIndicatorProps, cx: Scope<SurgeIndicatorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    gauge_chart().label(copy::SU_LABEL()).value(props.value).max(3.0).unit(copy::SU_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { SurgeIndicatorVariant::Arc => GaugeChartVariant::Arc, SurgeIndicatorVariant::Meter => GaugeChartVariant::Meter }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            stat_card().label(copy::SU_DEMAND()).value(Prop::bind(move || SharedString::from(copy::SU_TIMES().replace("{value}", &format!("{:.1}", props.value.get()))))).period(copy::SU_PERIOD()).trend(props.demand).variant(StatCardVariant::Ink)
                        )
                        .child(
                            text().text(copy::SU_WHY()).variant(TextVariant::Muted)
                        )
                        .child(
                            button().label(copy::SU_NOTIFY()).variant(ButtonVariant::Link).on_press(move || cx.emit(SurgeIndicatorEvent::Notify))
                        )
                )
        })
    })
}
