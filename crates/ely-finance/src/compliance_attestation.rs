//! 0449 ComplianceAttestation: the periodic attestation: each policy acknowledged, required ones gating the signature, the signer signing below. (compose b5d59089)

use ely_nsh_base::{ConsentFormVariant, StackVariant, consent_form, signature_pad, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ComplianceAttestation`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ComplianceAttestationProps {
    /// The policies, one paragraph each.
    #[prop(default)]
    pub policies: Prop<Vec<SharedString>>,
    /// Sheet or ink.
    #[prop(default)]
    pub variant: Prop<ComplianceAttestationVariant>,
}

/// The looks of [`ComplianceAttestation`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ComplianceAttestationVariant {
    /// A ruled sheet.
    #[default]
    Sheet,
    /// An inverted sheet.
    Ink,
}

/// What a [`ComplianceAttestation`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComplianceAttestationEvent {
    /// It was accepted and signed with this many strokes.
    #[args(strokes)]
    Attest(u32),
    /// It was declined.
    Decline,
}

/// the periodic attestation: each policy acknowledged, required ones gating the signature, the signer signing below.
#[component]
pub fn ComplianceAttestation(props: ComplianceAttestationProps, cx: Scope<ComplianceAttestationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let strokes = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    consent_form().title(copy::CF_TITLE()).terms(props.policies).required(copy::CF_REQUIRED()).optional(copy::CF_OPTIONAL()).accept(copy::CF_ACCEPT()).decline(copy::CF_DECLINE()).hint(copy::CF_HINT())
                        .variant(Prop::bind(move || match props.variant.get() { ComplianceAttestationVariant::Sheet => ConsentFormVariant::Sheet, ComplianceAttestationVariant::Ink => ConsentFormVariant::Ink }))
                        .on_accept(move |_: &bool| cx.emit(ComplianceAttestationEvent::Attest(strokes.get())))
                        .on_decline(move || cx.emit(ComplianceAttestationEvent::Decline))
                )
                .child(
                    signature_pad().label(copy::CF_SIGN()).prompt(copy::CF_PROMPT()).clear(copy::CF_CLEAR()).undo(copy::CF_UNDO()).signed(copy::CF_SIGNED()).baseline(copy::CF_BASELINE())
                        .on_change(move |n: &u32| strokes.set(*n))
                )
        })
    })
}
