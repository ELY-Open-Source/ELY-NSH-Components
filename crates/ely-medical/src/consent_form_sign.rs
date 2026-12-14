//! 0833 ConsentFormSign: consent before a procedure: the terms read to the end and accepted, then signed on the glass, with the signature kept once there is ink. (compose 3d84b62d)

use ely_nsh_base::{ButtonVariant, ConsentFormVariant, Size, StackVariant, button, consent_form, signature_pad, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ConsentFormSign`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ConsentFormSignProps {
    /// The procedure.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The terms, one paragraph each.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Sheet or ink terms.
    #[prop(default)]
    pub variant: Prop<ConsentFormSignVariant>,
    /// The pad's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`ConsentFormSign`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ConsentFormSignVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Ink.
    Ink,
}

/// What a [`ConsentFormSign`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConsentFormSignEvent {
    /// It was signed; whether the optional box was ticked.
    #[args(optional)]
    Sign(bool),
    /// It was declined.
    Decline,
}

/// consent before a procedure: the terms read to the end and accepted, then signed on the glass, with the signature kept once there is ink.
#[component]
pub fn ConsentFormSign(props: ConsentFormSignProps, cx: Scope<ConsentFormSignEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let accepted = signal(false);
            let optional = signal(false);
            let strokes = signal(0u32);
            let pad = dynamic(move || if !accepted.get() { stack().into_element() } else {
                stack().variant(StackVariant::Column)
                    .child(signature_pad().label(copy::CF_PAD()).prompt(copy::CF_PROMPT()).clear(copy::CF_CLEAR()).undo(copy::CF_UNDO()).signed(copy::CF_SIGNED()).baseline(copy::CF_BASELINE()).size(props.size.get()).on_change(move |n: &u32| strokes.set(*n)))
                    .child(button().label(copy::CF_SIGN()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || strokes.get() == 0)).on_press(move || cx.emit(ConsentFormSignEvent::Sign(optional.get()))))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    consent_form().title(props.title).terms(props.terms).required(copy::CF_REQUIRED()).optional(copy::CF_OPTIONAL()).accept(copy::CF_ACCEPT()).decline(copy::CF_DECLINE()).hint(copy::CF_HINT())
                        .variant(Prop::bind(move || match props.variant.get() { ConsentFormSignVariant::Sheet => ConsentFormVariant::Sheet, ConsentFormSignVariant::Ink => ConsentFormVariant::Ink }))
                        .on_accept(move |o: &bool| { optional.set(*o); accepted.set(true) })
                        .on_decline(move || cx.emit(ConsentFormSignEvent::Decline))
                )
                .child(
                    pad
                )
        })
    })
}
