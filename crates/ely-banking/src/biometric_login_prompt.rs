//! 0577 BiometricLoginPrompt: signing in by face or fingerprint: a dialog with a spinner while it looks, a note once it fails, a passcode or cancel instead. (compose 4b766c6f)

use ely_nsh_base::{ButtonVariant, CalloutVariant, DialogVariant, Size, SpinnerVariant, StackVariant, TextVariant, button, callout, dialog, spinner, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BiometricLoginPrompt`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BiometricLoginPromptProps {
    /// Whether the prompt is up.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Failed tries so far.
    #[prop(default)]
    pub failed: Prop<u32>,
    /// Outlined or alarm dialog.
    #[prop(default)]
    pub variant: Prop<BiometricLoginPromptVariant>,
}

/// The looks of [`BiometricLoginPrompt`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BiometricLoginPromptVariant {
    /// An outlined dialog.
    #[default]
    Outline,
    /// A dialog ruled in the alarm color.
    Destructive,
}

/// What a [`BiometricLoginPrompt`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BiometricLoginPromptEvent {
    /// The passcode was asked for.
    Passcode,
    /// The prompt was cancelled.
    Cancel,
}

/// signing in by face or fingerprint: a dialog with a spinner while it looks, a note once it fails, a passcode or cancel instead.
#[component]
pub fn BiometricLoginPrompt(props: BiometricLoginPromptProps, cx: Scope<BiometricLoginPromptEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let status = dynamic(move || if props.failed.get() == 0 {
                stack().variant(StackVariant::Center)
                    .child(spinner().label(copy::BL_LOOKING()).variant(SpinnerVariant::Dots).size(Size::Large))
                    .child(text().text(copy::BL_LOOK()).variant(TextVariant::Body))
                    .into_element()
            } else {
                callout().title(copy::BL_FAILED()).variant(CalloutVariant::Warning).body(copy::BL_TRIES().replace("{n}", &props.failed.get().to_string())).into_element()
            });
            dialog().open(props.open).title(copy::BL_TITLE()).size(Size::Small)
                .variant(Prop::bind(move || match props.variant.get() { BiometricLoginPromptVariant::Outline => DialogVariant::Outline, BiometricLoginPromptVariant::Destructive => DialogVariant::Destructive }))
                .on_close(move || cx.emit(BiometricLoginPromptEvent::Cancel))
                .child(
                    status
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::BL_PASSCODE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(BiometricLoginPromptEvent::Passcode))
                        )
                        .child(
                            button().label(copy::BL_CANCEL()).variant(ButtonVariant::Quiet).on_press(move || cx.emit(BiometricLoginPromptEvent::Cancel))
                        )
                )
        })
    })
}
