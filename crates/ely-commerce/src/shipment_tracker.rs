//! 0649 ShipmentTracker: a parcel's journey as stops from packed to delivered, the carrier and tracking number with a copy key, the expected day and a lamp while it moves. (compose bb3b4726)

use ely_nsh_base::{CopyButtonVariant, LedIndicatorVariant, MonoReadoutVariant, PanelVariant, Size, StackVariant, StepIndicatorVariant, TextVariant, copy_button, led_indicator, mono_readout, panel, stack, step_indicator, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShipmentTracker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShipmentTrackerProps {
    /// The stop it has reached.
    #[prop(default)]
    pub stage: Prop<u32>,
    /// The carrier.
    #[prop(default)]
    pub carrier: Prop<SharedString>,
    /// The tracking number.
    #[prop(default)]
    pub number: Prop<SharedString>,
    /// When it is expected.
    #[prop(default)]
    pub eta: Prop<SharedString>,
    /// Stops or numbered stops.
    #[prop(default)]
    pub variant: Prop<ShipmentTrackerVariant>,
    /// The stops' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`ShipmentTracker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShipmentTrackerVariant {
    /// Plain stops.
    #[default]
    Stops,
    /// Numbered stops.
    Numbered,
}

/// What a [`ShipmentTracker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShipmentTrackerEvent {
    /// The tracking number was copied.
    Copy,
}

/// a parcel's journey as stops from packed to delivered, the carrier and tracking number with a copy key, the expected day and a lamp while it moves.
#[component]
pub fn ShipmentTracker(props: ShipmentTrackerProps, cx: Scope<ShipmentTrackerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::TR_TITLE()).meta(props.carrier).variant(PanelVariant::Ruled)
                .child(
                    step_indicator().items(split(copy::TR_STAGES())).value(props.stage).step_label(copy::TR_STEP()).complete(copy::TR_DONE()).current(copy::TR_NOW()).upcoming(copy::TR_NEXT()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { ShipmentTrackerVariant::Stops => StepIndicatorVariant::Stops, ShipmentTrackerVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::TR_NUMBER()).value(props.number).variant(MonoReadoutVariant::Frame).size(Size::Small)
                        )
                        .child(
                            copy_button().value(props.number).label(copy::TR_COPY()).variant(CopyButtonVariant::Outline).on_copy(move || cx.emit(ShipmentTrackerEvent::Copy))
                        )
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(copy::TR_MOVING()).lit(Prop::bind(move || (1..4).contains(&props.stage.get()))).on(copy::TR_MOVING_ON()).off(copy::TR_MOVING_OFF()).variant(LedIndicatorVariant::Signal)
                        )
                        .child(
                            text().variant(TextVariant::Body).text(Prop::bind(move || SharedString::from(copy::TR_ETA().replace("{when}", &props.eta.get()))))
                        )
                )
        })
    })
}
