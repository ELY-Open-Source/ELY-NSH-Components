//! 1776 ReservationHold: a vehicle held for the user: what is held, the time left to reach it, a key to hold it longer, and a cancel that asks first. (compose cd2e5442)

use ely_nsh_base::{CardVariant, CountdownVariant, InlineConfirmVariant, card, countdown, inline_confirm};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReservationHold`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReservationHoldProps {
    /// The vehicle held.
    #[prop(default)]
    pub vehicle: Prop<SharedString>,
    /// When the hold ends, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub until: Prop<f64>,
    /// Keycap or inline countdown.
    #[prop(default)]
    pub variant: Prop<ReservationHoldVariant>,
}

/// The looks of [`ReservationHold`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReservationHoldVariant {
    /// A keycap countdown.
    #[default]
    Keys,
    /// An inline countdown.
    Inline,
}

/// What a [`ReservationHold`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReservationHoldEvent {
    /// Hold longer was pressed.
    Extend,
    /// The cancel was confirmed.
    Cancel,
}

/// a vehicle held for the user: what is held, the time left to reach it, a key to hold it longer, and a cancel that asks first.
#[component]
pub fn ReservationHold(props: ReservationHoldProps, cx: Scope<ReservationHoldEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(copy::RH_TITLE()).body(props.vehicle).action(copy::RH_EXTEND()).variant(CardVariant::Rail)
                .on_action(move || cx.emit(ReservationHoldEvent::Extend))
                .child(
                    countdown().label(copy::RH_LEFT()).target(props.until).units(split(copy::RH_UNITS())).done(copy::RH_EXPIRED())
                        .variant(Prop::bind(move || match props.variant.get() { ReservationHoldVariant::Keys => CountdownVariant::Segments, ReservationHoldVariant::Inline => CountdownVariant::Inline }))
                )
                .child(
                    inline_confirm().action(copy::RH_CANCEL()).prompt(copy::RH_SURE()).confirm(copy::RH_YES()).cancel(copy::RH_NO()).done(copy::RH_CANCELLED()).variant(InlineConfirmVariant::Danger)
                        .on_confirm(move || cx.emit(ReservationHoldEvent::Cancel))
                )
        })
    })
}
