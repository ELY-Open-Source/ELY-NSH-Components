//! 1052 MfaChallenge: the second step of signing in: the method picked, its code typed into cells, a timer before another code can be sent, and a tick to trust this device. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, CountdownVariant, HeadingVariant, OtpInputVariant, Size, StackVariant, button, checkbox, countdown, heading, otp_input, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MfaChallenge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MfaChallengeProps {
    /// The ways to get a code; the last takes an eight-character recovery code.
    #[prop(default)]
    pub methods: Prop<Vec<SharedString>>,
    /// The last code was rejected.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// When another code may be sent, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub resend: Prop<f64>,
    /// Digit cells or PIN dots.
    #[prop(default)]
    pub variant: Prop<MfaChallengeVariant>,
    /// The cells' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`MfaChallenge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MfaChallengeVariant {
    /// Digit cells.
    #[default]
    Code,
    /// PIN dots.
    Pin,
}

/// What a [`MfaChallenge`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MfaChallengeEvent {
    /// A code was typed in full.
    #[args(method, code, trust)]
    Verify(u32, String, bool),
    /// Another code was asked for.
    Resend,
}

/// the second step of signing in: the method picked, its code typed into cells, a timer before another code can be sent, and a tick to trust this device.
#[component]
pub fn MfaChallenge(props: MfaChallengeProps, cx: Scope<MfaChallengeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let method = signal(0u32);
            let trust = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let recovery = move || props.methods.with(|m| m.len() > 1 && method.get() as usize == m.len() - 1);
            stack().variant(StackVariant::Center)
                .child(
                    heading().text(copy::MC_TITLE()).variant(HeadingVariant::Title)
                )
                .child(
                    segmented_control().label(copy::MC_METHOD()).items(props.methods).value(Prop::bind(move || method.get())).size(Size::Small).on_change(move |i: &u32| method.set(*i))
                )
                .child(
                    otp_input().label(Prop::bind(move || SharedString::from(if recovery() { copy::MC_RECOVERY() } else { copy::MC_CODE() }))).length(Prop::bind(move || if recovery() { 8 } else { 6 })).invalid(props.invalid).size(props.size)
                        .variant(Prop::bind(move || if recovery() { OtpInputVariant::Letters } else { match props.variant.get() { MfaChallengeVariant::Code => OtpInputVariant::Code, MfaChallengeVariant::Pin => OtpInputVariant::Pin } }))
                        .on_complete(move |v: &String| cx.emit(MfaChallengeEvent::Verify(method.get(), v.clone(), trust.get())))
                )
                .child(
                    checkbox().label(copy::MC_TRUST()).size(Size::Small).on_change(move |v: &bool| trust.set(*v))
                )
                .child(
                    countdown().label(copy::MC_WAIT()).target(props.resend).units(split(copy::MC_UNITS())).done(copy::MC_READY()).variant(CountdownVariant::Inline).size(Size::Small)
                )
                .child(
                    button().label(copy::MC_RESEND()).variant(ButtonVariant::Link).on_press(move || cx.emit(MfaChallengeEvent::Resend))
                )
        })
    })
}
