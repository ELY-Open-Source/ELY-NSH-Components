//! 1787 FlightResultCard: one flight found: leave and land times, the airline, the airports in order, the stops on a badge, the price, and a key to pick it. (compose f117ead0)

use ely_nsh_base::{BadgeVariant, BreadcrumbVariant, CardVariant, StackVariant, badge, breadcrumb, card, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FlightResultCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FlightResultCardProps {
    /// Leave and land, as shown.
    #[prop(default)]
    pub times: Prop<SharedString>,
    /// The airline and how long it takes.
    #[prop(default)]
    pub airline: Prop<SharedString>,
    /// The airports in order.
    #[prop(default)]
    pub airports: Prop<Vec<SharedString>>,
    /// The stops on the way.
    #[prop(default)]
    pub stops: Prop<u32>,
    /// The price, as shown.
    #[prop(default)]
    pub price: Prop<SharedString>,
    /// Outline or ink card.
    #[prop(default)]
    pub variant: Prop<FlightResultCardVariant>,
}

/// The looks of [`FlightResultCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FlightResultCardVariant {
    /// An outline card.
    #[default]
    Outline,
    /// An ink card.
    Ink,
}

/// What a [`FlightResultCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FlightResultCardEvent {
    /// Select was pressed.
    Select,
}

/// one flight found: leave and land times, the airline, the airports in order, the stops on a badge, the price, and a key to pick it.
#[component]
pub fn FlightResultCard(props: FlightResultCardProps, cx: Scope<FlightResultCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(props.times).body(props.airline).meta(props.price).action(copy::FR_SELECT())
                .variant(Prop::bind(move || match props.variant.get() { FlightResultCardVariant::Outline => CardVariant::Outline, FlightResultCardVariant::Ink => CardVariant::Ink }))
                .on_action(move || cx.emit(FlightResultCardEvent::Select))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            breadcrumb().items(props.airports).label(copy::FR_ROUTE()).expand(copy::FR_MORE()).variant(BreadcrumbVariant::Slash)
                        )
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::FR_STOPS()).into_iter().nth(props.stops.get().min(2) as usize).unwrap_or_default()))).variant(BadgeVariant::Outline)
                        )
                )
        })
    })
}
