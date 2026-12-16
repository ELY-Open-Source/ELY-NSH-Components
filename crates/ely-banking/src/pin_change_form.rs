//! 0518 PinChangeForm: a new card PIN: the current one, the new one and the new one again, each in masked cells; a mismatch is named before it is sent. (compose e926d1c2)

use ely_nsh_base::{FormVariant, OtpInputVariant, Size, form, otp_input};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PinChangeForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PinChangeFormProps {
    /// The PIN's digits.
    #[prop(default)]
    pub length: Prop<u32>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<PinChangeFormVariant>,
    /// The cells' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`PinChangeForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PinChangeFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`PinChangeForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PinChangeFormEvent {
    /// The new PIN was sent.
    #[args(current, new_pin)]
    Change(String, String),
}

/// a new card PIN: the current one, the new one and the new one again, each in masked cells; a mismatch is named before it is sent.
#[component]
pub fn PinChangeForm(props: PinChangeFormProps, cx: Scope<PinChangeFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let current = signal(String::new());
            let fresh = signal(String::new());
            let again = signal(String::new());
            let full = move |s: String| s.len() as u32 == props.length.get();
            let problem = move || if !full(current.get()) || !full(fresh.get()) || !full(again.get()) { copy::PC_INCOMPLETE() } else if fresh.get() != again.get() { copy::PC_MISMATCH() } else if fresh.get() == current.get() { copy::PC_SAME() } else { SharedString::default() };
            form().title(copy::PC_TITLE()).submit(copy::PC_SUBMIT())
                .invalid(Prop::bind(move || !problem().is_empty())).message(Prop::bind(move || SharedString::from(problem())))
                .variant(Prop::bind(move || match props.variant.get() { PinChangeFormVariant::Sheet => FormVariant::Sheet, PinChangeFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(PinChangeFormEvent::Change(current.get(), fresh.get())))
                .child(
                    otp_input().label(copy::PC_CURRENT()).length(props.length).variant(OtpInputVariant::Pin).size(props.size).on_change(move |v: &String| current.set(v.clone()))
                )
                .child(
                    otp_input().label(copy::PC_NEW()).length(props.length).variant(OtpInputVariant::Pin).size(props.size).on_change(move |v: &String| fresh.set(v.clone()))
                )
                .child(
                    otp_input().label(copy::PC_AGAIN()).length(props.length).variant(OtpInputVariant::Pin).size(props.size).on_change(move |v: &String| again.set(v.clone()))
                        .invalid(Prop::bind(move || full(again.get()) && fresh.get() != again.get()))
                )
        })
    })
}
