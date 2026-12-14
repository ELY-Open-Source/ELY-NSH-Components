//! 1626 OdometerTrip: the odometer total, and trip A or B on rolling wheels with a reset. (compose eaaaed5c)

use ely_nsh_base::{Size, StackVariant, TapeCounterVariant, number_display, segmented_control, stack, tape_counter};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OdometerTrip`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OdometerTripProps {
    /// The total distance.
    #[prop(default)]
    pub total: Prop<f64>,
    /// Trip A and trip B.
    #[prop(default)]
    pub trips: Prop<Vec<i32>>,
    /// The trip shown: 0 A, 1 B.
    #[prop(default)]
    pub trip: Prop<u32>,
    /// Drum or ink wheels.
    #[prop(default)]
    pub variant: Prop<OdometerTripVariant>,
}

/// The looks of [`OdometerTrip`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OdometerTripVariant {
    /// Drum wheels.
    #[default]
    Drum,
    /// Ink wheels.
    Ink,
}

/// What a [`OdometerTrip`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OdometerTripEvent {
    /// Another trip was chosen.
    #[args(trip)]
    Trip(u32),
    /// The trip was reset.
    #[args(trip)]
    Reset(u32),
}

/// the odometer total, and trip A or B on rolling wheels with a reset.
#[component]
pub fn OdometerTrip(props: OdometerTripProps, cx: Scope<OdometerTripEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = signal(props.trip.get_untracked());
            effect(move || shown.set(props.trip.get()));
            stack().variant(StackVariant::Column)
                .child(
                    number_display().label(copy::OD_TOTAL()).value(props.total).unit(copy::OD_UNIT())
                )
                .child(
                    segmented_control().label(copy::OD_TRIP()).items(split(copy::OD_TRIPS())).value(Prop::bind(move || shown.get())).size(Size::Small)
                        .on_change(move |i: &u32| { shown.set(*i); cx.emit(OdometerTripEvent::Trip(*i)) })
                )
                .child(
                    tape_counter().label(copy::OD_TRIP()).value(Prop::bind(move || props.trips.with(|t| t.get(shown.get() as usize).copied().unwrap_or(0)))).labels(split(copy::OD_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { OdometerTripVariant::Drum => TapeCounterVariant::Drum, OdometerTripVariant::Ink => TapeCounterVariant::Ink }))
                        .on_reset(move || cx.emit(OdometerTripEvent::Reset(shown.get())))
                )
        })
    })
}
