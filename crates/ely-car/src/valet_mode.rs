//! 1687 ValetMode: valet mode: what it limits, a four-digit PIN to turn it on or off, and whether it is on. (compose eaaaed5c)

use ely_nsh_base::{BadgeVariant, CalloutVariant, OtpInputVariant, StackVariant, badge, callout, otp_input, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ValetMode`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ValetModeProps {
    /// Valet mode is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The PIN was wrong.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// A note or warning callout.
    #[prop(default)]
    pub variant: Prop<ValetModeVariant>,
}

/// The looks of [`ValetMode`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ValetModeVariant {
    /// A note.
    #[default]
    Note,
    /// A warning.
    Warning,
}

/// What a [`ValetMode`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ValetModeEvent {
    /// Four digits were entered.
    #[args(pin)]
    Pin(String),
}

/// valet mode: what it limits, a four-digit PIN to turn it on or off, and whether it is on.
#[component]
pub fn ValetMode(props: ValetModeProps, cx: Scope<ValetModeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    callout().title(copy::VM_TITLE()).body(copy::VM_LIMITS())
                        .variant(Prop::bind(move || match props.variant.get() { ValetModeVariant::Note => CalloutVariant::Note, ValetModeVariant::Warning => CalloutVariant::Warning }))
                )
                .child(
                    badge().label(Prop::bind(move || SharedString::from(if props.checked.get() { copy::VM_ON() } else { copy::VM_OFF() }))).variant(Prop::bind(move || if props.checked.get() { BadgeVariant::Live } else { BadgeVariant::Outline }))
                )
                .child(
                    otp_input().label(copy::VM_PIN()).length(4).invalid(props.invalid).variant(OtpInputVariant::Pin)
                        .on_complete(move |p: &String| cx.emit(ValetModeEvent::Pin(p.clone())))
                )
        })
    })
}
