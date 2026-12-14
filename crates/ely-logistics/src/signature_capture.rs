//! 0783 SignatureCapture: the recipient signs on the glass, prints their name, and the signature is kept once there is ink and a name. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, PanelVariant, SignaturePadVariant, Size, button, panel, signature_pad, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SignatureCapture`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SignatureCaptureProps {
    /// The name expected.
    #[prop(default)]
    pub recipient: Prop<SharedString>,
    /// A line or grid pad.
    #[prop(default)]
    pub variant: Prop<SignatureCaptureVariant>,
    /// The pad's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`SignatureCapture`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SignatureCaptureVariant {
    /// A signing line.
    #[default]
    Line,
    /// A grid.
    Grid,
}

/// What a [`SignatureCapture`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SignatureCaptureEvent {
    /// The signature was kept.
    #[args(name)]
    Keep(String),
}

/// the recipient signs on the glass, prints their name, and the signature is kept once there is ink and a name.
#[component]
pub fn SignatureCapture(props: SignatureCaptureProps, cx: Scope<SignatureCaptureEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let strokes = signal(0u32);
            let name = signal(String::new());
            effect(move || name.set(props.recipient.get().to_string()));
            panel().title(copy::SG_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    signature_pad().label(copy::SG_PAD()).prompt(copy::SG_PROMPT()).clear(copy::SG_CLEAR()).undo(copy::SG_UNDO()).signed(copy::SG_SIGNED()).baseline(copy::SG_BASELINE()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { SignatureCaptureVariant::Line => SignaturePadVariant::Line, SignatureCaptureVariant::Grid => SignaturePadVariant::Grid }))
                        .on_change(move |n: &u32| strokes.set(*n))
                )
                .child(
                    text_field().label(copy::SG_NAME()).value(Prop::bind(move || SharedString::from(name.get()))).placeholder(copy::SG_NAME_HINT()).on_change(move |v: &String| name.set(v.clone()))
                )
                .child(
                    button().label(copy::SG_KEEP()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || strokes.get() == 0 || name.with(|n| n.trim().is_empty())))
                        .on_press(move || cx.emit(SignatureCaptureEvent::Keep(name.get())))
                )
        })
    })
}
