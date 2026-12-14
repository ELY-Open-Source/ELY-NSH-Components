//! 0576 TermsAcceptance: the account's terms read to the end before they can be accepted, marketing consent kept separate, the full PDF one link away. (compose 4b766c6f)

use ely_nsh_base::{ConsentFormVariant, LinkVariant, StackVariant, consent_form, link, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TermsAcceptance`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TermsAcceptanceProps {
    /// The terms, one paragraph each.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// A sheet or ink box.
    #[prop(default)]
    pub variant: Prop<TermsAcceptanceVariant>,
}

/// The looks of [`TermsAcceptance`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TermsAcceptanceVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// An ink box.
    Ink,
}

/// What a [`TermsAcceptance`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TermsAcceptanceEvent {
    /// The terms were accepted, with marketing consent or not.
    #[args(marketing)]
    Accept(bool),
    /// The terms were declined.
    Decline,
    /// The full terms were asked for.
    Pdf,
}

/// the account's terms read to the end before they can be accepted, marketing consent kept separate, the full PDF one link away.
#[component]
pub fn TermsAcceptance(props: TermsAcceptanceProps, cx: Scope<TermsAcceptanceEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    consent_form().title(copy::TA_TITLE()).terms(props.terms).required(copy::TA_REQUIRED()).optional(copy::TA_OPTIONAL()).accept(copy::TA_ACCEPT()).decline(copy::TA_DECLINE()).hint(copy::TA_HINT())
                        .variant(Prop::bind(move || match props.variant.get() { TermsAcceptanceVariant::Sheet => ConsentFormVariant::Sheet, TermsAcceptanceVariant::Ink => ConsentFormVariant::Ink }))
                        .on_accept(move |m: &bool| cx.emit(TermsAcceptanceEvent::Accept(*m)))
                        .on_decline(move || cx.emit(TermsAcceptanceEvent::Decline))
                )
                .child(
                    link().text(copy::TA_PDF()).variant(LinkVariant::External).on_press(move || cx.emit(TermsAcceptanceEvent::Pdf))
                )
        })
    })
}
