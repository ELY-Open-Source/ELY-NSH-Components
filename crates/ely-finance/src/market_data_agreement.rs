//! 0469 MarketDataAgreement: the exchange data agreement: professional status declared, the terms accepted with the required ones gating it. (compose b5d59089)

use ely_nsh_base::{ConsentFormVariant, RadioGroupVariant, StackVariant, consent_form, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MarketDataAgreement`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MarketDataAgreementProps {
    /// The agreement, one paragraph each.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Sheet or ink.
    #[prop(default)]
    pub variant: Prop<MarketDataAgreementVariant>,
}

/// The looks of [`MarketDataAgreement`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MarketDataAgreementVariant {
    /// A ruled sheet.
    #[default]
    Sheet,
    /// An inverted sheet.
    Ink,
}

/// What a [`MarketDataAgreement`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MarketDataAgreementEvent {
    /// Accepted as non-professional (0) or professional (1).
    #[args(status)]
    Sign(u32),
    /// It was declined.
    Decline,
}

/// the exchange data agreement: professional status declared, the terms accepted with the required ones gating it.
#[component]
pub fn MarketDataAgreement(props: MarketDataAgreementProps, cx: Scope<MarketDataAgreementEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let status = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::MD_STATUS()).items(split(copy::MD_STATUSES())).hints(split(copy::MD_STATUS_HINTS())).value(Prop::bind(move || status.get())).variant(RadioGroupVariant::List)
                        .on_change(move |i: &u32| status.set(*i))
                )
                .child(
                    consent_form().title(copy::MD_TITLE()).terms(props.terms).required(copy::MD_REQUIRED()).optional(copy::MD_OPTIONAL()).accept(copy::MD_ACCEPT()).decline(copy::MD_DECLINE()).hint(copy::MD_HINT())
                        .variant(Prop::bind(move || match props.variant.get() { MarketDataAgreementVariant::Sheet => ConsentFormVariant::Sheet, MarketDataAgreementVariant::Ink => ConsentFormVariant::Ink }))
                        .on_accept(move |_: &bool| cx.emit(MarketDataAgreementEvent::Sign(status.get())))
                        .on_decline(move || cx.emit(MarketDataAgreementEvent::Decline))
                )
        })
    })
}
