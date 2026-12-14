//! 2374 CapacityAuction: a capacity auction: the round, the clearing price so far, the time left in the round, and an offer to submit. (compose df1b3680)

use ely_nsh_base::{ButtonVariant, CountdownVariant, NumberFieldVariant, NumberRange, SegmentDisplayVariant, Size, StackVariant, StepIndicatorVariant, button, countdown, number_field, segment_display, stack, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CapacityAuction`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CapacityAuctionProps {
    /// The round now, from 0.
    #[prop(default)]
    pub round: Prop<u32>,
    /// The clearing price so far.
    #[prop(default)]
    pub price: Prop<SharedString>,
    /// When the round closes, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub closes: Prop<f64>,
    /// The capacity offered, in MW.
    #[prop(default)]
    pub offer: Prop<f64>,
    /// Stops or numbers.
    #[prop(default)]
    pub variant: Prop<CapacityAuctionVariant>,
}

/// The looks of [`CapacityAuction`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CapacityAuctionVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbers.
    Numbered,
}

/// What a [`CapacityAuction`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CapacityAuctionEvent {
    /// An offer was submitted.
    #[args(capacity)]
    Offer(f64),
}

/// a capacity auction: the round, the clearing price so far, the time left in the round, and an offer to submit.
#[component]
pub fn CapacityAuction(props: CapacityAuctionProps, cx: Scope<CapacityAuctionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let mw = signal(props.offer.get_untracked());
            effect(move || mw.set(props.offer.get()));
            stack().variant(StackVariant::Column)
                .child(
                    step_indicator().items(split(copy::CK_ROUNDS())).value(props.round).step_label(copy::CK_STEP()).complete(copy::CK_COMPLETE()).current(copy::CK_CURRENT()).upcoming(copy::CK_UPCOMING())
                        .variant(Prop::bind(move || match props.variant.get() { CapacityAuctionVariant::Stops => StepIndicatorVariant::Stops, CapacityAuctionVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::CK_PRICE()).value(props.price).unit(copy::CK_UNIT()).places(7).variant(SegmentDisplayVariant::Led)
                        )
                        .child(
                            countdown().label(copy::CK_CLOSES()).target(props.closes).units(split(copy::CK_UNITS())).done(copy::CK_CLOSED()).variant(CountdownVariant::Inline).size(Size::Small)
                        )
                )
                .child(
                    number_field().label(copy::CK_OFFER()).value(Prop::bind(move || mw.get())).range(NumberRange::new(0.0, 2000.0, 1.0)).units(vec![SharedString::from(copy::CK_MW())]).variant(NumberFieldVariant::Unit).on_change(move |v: &f64| mw.set(*v))
                )
                .child(
                    button().label(copy::CK_SUBMIT()).variant(ButtonVariant::Primary).on_press(move || cx.emit(CapacityAuctionEvent::Offer(mw.get_untracked())))
                )
        })
    })
}
