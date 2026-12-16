//! 0849 ReferralCard: a referral to a specialist: the specialty and clinic, why, until when it is valid, how far it has got from referred to seen, and a key to book. (compose 7c58d73b)

use ely_nsh_base::{ButtonVariant, CardVariant, StepIndicatorVariant, TextVariant, button, card, step_indicator, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReferralCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReferralCardProps {
    /// The specialty referred to.
    #[prop(default)]
    pub specialty: Prop<SharedString>,
    /// The clinic.
    #[prop(default)]
    pub clinic: Prop<SharedString>,
    /// Why.
    #[prop(default)]
    pub reason: Prop<SharedString>,
    /// Valid until.
    #[prop(default)]
    pub expires: Prop<SharedString>,
    /// 0 referred, 1 booked, 2 seen.
    #[prop(default)]
    pub stage: Prop<u32>,
    /// Stop or numbered steps.
    #[prop(default)]
    pub variant: Prop<ReferralCardVariant>,
}

/// The looks of [`ReferralCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReferralCardVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered steps.
    Numbered,
}

/// What a [`ReferralCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReferralCardEvent {
    /// Booking was asked for.
    Book,
}

/// a referral to a specialist: the specialty and clinic, why, until when it is valid, how far it has got from referred to seen, and a key to book.
#[component]
pub fn ReferralCard(props: ReferralCardProps, cx: Scope<ReferralCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let valid = move || SharedString::from(copy::RF_VALID().replace("{date}", &props.expires.get()));
            card().title(props.specialty).body(props.reason).meta(Prop::bind(valid)).variant(CardVariant::Rail)
                .child(
                    text().text(props.clinic).variant(TextVariant::Muted)
                )
                .child(
                    step_indicator().items(split(copy::RF_STAGES())).value(props.stage).step_label(copy::RF_STEP()).complete(copy::RF_DONE()).current(copy::RF_NOW()).upcoming(copy::RF_NEXT())
                        .variant(Prop::bind(move || match props.variant.get() { ReferralCardVariant::Stops => StepIndicatorVariant::Stops, ReferralCardVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    button().label(copy::RF_BOOK()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || props.stage.get() > 0)).on_press(move || cx.emit(ReferralCardEvent::Book))
                )
        })
    })
}
