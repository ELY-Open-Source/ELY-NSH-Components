//! 0765 VehicleCard: one vehicle: plate and model, its state as a dot, fuel on a needle, odometer and service figures, and its log opened by a key. (compose ad5a89da)

use ely_nsh_base::{AnalogGaugeVariant, CardVariant, DescriptionListVariant, StackVariant, StatusDotVariant, analog_gauge, card, description_list, stack, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VehicleCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VehicleCardProps {
    /// The plate.
    #[prop(default)]
    pub plate: Prop<SharedString>,
    /// Make and model.
    #[prop(default)]
    pub model: Prop<SharedString>,
    /// 0 on the road, 1 idle, 2 busy, 3 off.
    #[prop(default)]
    pub state: Prop<u32>,
    /// Fuel left, 0 to 100.
    #[prop(default)]
    pub fuel: Prop<f32>,
    /// Odometer, next service and driver.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// A panel or ink gauge.
    #[prop(default)]
    pub variant: Prop<VehicleCardVariant>,
}

/// The looks of [`VehicleCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VehicleCardVariant {
    /// A panel gauge.
    #[default]
    Panel,
    /// An ink gauge.
    Ink,
}

/// What a [`VehicleCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VehicleCardEvent {
    /// The log was asked for.
    Log,
}

/// one vehicle: plate and model, its state as a dot, fuel on a needle, odometer and service figures, and its log opened by a key.
#[component]
pub fn VehicleCard(props: VehicleCardProps, cx: Scope<VehicleCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.plate).meta(props.model).action(copy::VC_LOG()).variant(CardVariant::Rail).on_action(move || cx.emit(VehicleCardEvent::Log))
                .child(
                    status_dot().label(Prop::bind(move || split(copy::VC_STATES()).get(props.state.get() as usize).cloned().unwrap_or_default()))
                        .variant(Prop::bind(move || match props.state.get() { 0 => StatusDotVariant::Online, 1 => StatusDotVariant::Idle, 2 => StatusDotVariant::Busy, _ => StatusDotVariant::Offline }))
                )
                .child(
                    stack().variant(StackVariant::Fold)
                        .child(
                            analog_gauge().label(copy::VC_FUEL()).value(props.fuel).min(0.0).max(100.0).labels(split(copy::VC_FUEL_WORDS()))
                                .variant(Prop::bind(move || match props.variant.get() { VehicleCardVariant::Panel => AnalogGaugeVariant::Panel, VehicleCardVariant::Ink => AnalogGaugeVariant::Ink }))
                        )
                        .child(
                            description_list().title(copy::VC_FIGURES()).terms(split(copy::VC_TERMS())).details(props.details).variant(DescriptionListVariant::Rows)
                        )
                )
        })
    })
}
