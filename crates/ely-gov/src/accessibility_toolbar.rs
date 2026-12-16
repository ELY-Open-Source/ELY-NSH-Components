//! 2430 AccessibilityToolbar: the accessibility bar: the text size in three steps, and keys for high contrast, reading aloud and pausing motion. (compose 5fb7f096)

use ely_nsh_base::{Size, StackVariant, ToggleButtonVariant, segmented_control, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AccessibilityToolbar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AccessibilityToolbarProps {
    /// The text size step.
    #[prop(default)]
    pub scale: Prop<u32>,
    /// High contrast is on.
    #[prop(default)]
    pub contrast: Prop<bool>,
    /// Reading aloud is on.
    #[prop(default)]
    pub speech: Prop<bool>,
    /// Motion is paused.
    #[prop(default)]
    pub still: Prop<bool>,
    /// Ink or accent keys.
    #[prop(default)]
    pub variant: Prop<AccessibilityToolbarVariant>,
}

/// The looks of [`AccessibilityToolbar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AccessibilityToolbarVariant {
    /// Ink keys.
    #[default]
    Ink,
    /// Accent keys.
    Accent,
}

/// What a [`AccessibilityToolbar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AccessibilityToolbarEvent {
    /// The text size changed.
    #[args(step)]
    Scale(u32),
    /// High contrast was switched.
    #[args(on)]
    Contrast(bool),
    /// Reading aloud was switched.
    #[args(on)]
    Speech(bool),
    /// Motion was paused or resumed.
    #[args(on)]
    Still(bool),
}

/// the accessibility bar: the text size in three steps, and keys for high contrast, reading aloud and pausing motion.
#[component]
pub fn AccessibilityToolbar(props: AccessibilityToolbarProps, cx: Scope<AccessibilityToolbarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let look = move || match props.variant.get() { AccessibilityToolbarVariant::Ink => ToggleButtonVariant::Ink, AccessibilityToolbarVariant::Accent => ToggleButtonVariant::Accent };
            stack().variant(StackVariant::Row)
                .child(
                    segmented_control().label(copy::AX_SIZE()).items(split(copy::AX_SIZES())).value(props.scale).size(Size::Small).on_change(move |i: &u32| cx.emit(AccessibilityToolbarEvent::Scale(*i)))
                )
                .child(
                    toggle_button().label(copy::AX_CONTRAST()).pressed(props.contrast).variant(Prop::bind(look)).size(Size::Small).on_change(move |b: &bool| cx.emit(AccessibilityToolbarEvent::Contrast(*b)))
                )
                .child(
                    toggle_button().label(copy::AX_SPEECH()).pressed(props.speech).variant(Prop::bind(look)).size(Size::Small).on_change(move |b: &bool| cx.emit(AccessibilityToolbarEvent::Speech(*b)))
                )
                .child(
                    toggle_button().label(copy::AX_STILL()).pressed(props.still).variant(Prop::bind(look)).size(Size::Small).on_change(move |b: &bool| cx.emit(AccessibilityToolbarEvent::Still(*b)))
                )
        })
    })
}
