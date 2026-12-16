//! 1780 RentalAgreement: the rental agreement: the clauses to read through, the boxes to accept, and a pad to sign on. (compose cd2e5442)

use ely_nsh_base::{ConsentFormVariant, SignaturePadVariant, StackVariant, consent_form, signature_pad, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RentalAgreement`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RentalAgreementProps {
    /// The agreement, one paragraph each.
    #[prop(default)]
    pub clauses: Prop<Vec<SharedString>>,
    /// A sheet or ink.
    #[prop(default)]
    pub variant: Prop<RentalAgreementVariant>,
}

/// The looks of [`RentalAgreement`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RentalAgreementVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Ink.
    Ink,
}

/// What a [`RentalAgreement`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RentalAgreementEvent {
    /// Accept was pressed; true when the optional box was ticked.
    #[args(offers)]
    Accept(bool),
    /// Decline was pressed.
    Decline,
    /// The signature changed.
    #[args(strokes)]
    Sign(u32),
}

/// the rental agreement: the clauses to read through, the boxes to accept, and a pad to sign on.
#[component]
pub fn RentalAgreement(props: RentalAgreementProps, cx: Scope<RentalAgreementEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    consent_form().title(copy::AG_TITLE()).terms(props.clauses).required(copy::AG_REQUIRED()).optional(copy::AG_OPTIONAL()).accept(copy::AG_ACCEPT()).decline(copy::AG_DECLINE()).hint(copy::AG_HINT())
                        .variant(Prop::bind(move || match props.variant.get() { RentalAgreementVariant::Sheet => ConsentFormVariant::Sheet, RentalAgreementVariant::Ink => ConsentFormVariant::Ink }))
                        .on_accept(move |b: &bool| cx.emit(RentalAgreementEvent::Accept(*b))).on_decline(move || cx.emit(RentalAgreementEvent::Decline))
                )
                .child(
                    signature_pad().label(copy::AG_SIGN()).prompt(copy::AG_SIGN_HINT()).clear(copy::AG_CLEAR()).undo(copy::AG_UNDO()).signed(copy::AG_SIGNED()).baseline(copy::AG_BASELINE()).variant(SignaturePadVariant::Line)
                        .on_change(move |n: &u32| cx.emit(RentalAgreementEvent::Sign(*n)))
                )
        })
    })
}
